//! FQ SourceContext: query-scoped snapshots, cancellation and page validation.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::source_provider::*;
use crate::collections::dataframe::{pl::DataType, GDSDataFrame};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

#[derive(Debug, Clone, Copy, Default)]
pub struct SourceStats {
    pub scans: usize,
    pub lookups: usize,
    pub expansions: usize,
    pub pages: usize,
    pub rows: usize,
}
struct OpenedReadContext {
    context: SourceReadContext,
    close: Box<dyn FnOnce() -> SourceResult<()> + Send>,
}
#[derive(Default)]
pub struct SourceContext {
    signal: CancellationToken,
    reads: HashMap<usize, OpenedReadContext>,
    stats: Arc<Mutex<SourceStats>>,
    closed: bool,
}
impl SourceContext {
    pub fn signal(&self) -> CancellationToken {
        self.signal.clone()
    }
    pub fn cancel(&self) {
        self.signal.cancel();
    }
    pub fn stats(&self) -> SourceStats {
        *self.stats.lock().expect("source stats")
    }
    fn read_context<P: SourceProvider + ?Sized + 'static>(
        &mut self,
        provider: Arc<P>,
    ) -> SourceResult<SourceReadContext> {
        self.signal.check()?;
        if self.closed {
            return Err(SourceError::Cancelled);
        }
        let key = Arc::as_ptr(&provider) as *const () as usize;
        if let Some(opened) = self.reads.get(&key) {
            return Ok(opened.context.clone());
        }
        let snapshot = provider.open_read_context()?;
        let context = SourceReadContext {
            signal: self.signal.clone(),
            snapshot: snapshot.clone(),
        };
        let closed_snapshot = snapshot;
        self.reads.insert(
            key,
            OpenedReadContext {
                context: context.clone(),
                close: Box::new(move || provider.close_read_context(closed_snapshot)),
            },
        );
        Ok(context)
    }
    fn pages(&self, pages: SourcePages, link: bool, name: String) -> SourcePages {
        Box::new(CheckedPages {
            pages,
            signal: self.signal.clone(),
            stats: self.stats.clone(),
            link,
            name,
            finished: false,
        })
    }
    pub fn scan_nodes(
        &mut self,
        provider: &Arc<dyn NodeSourceProvider>,
        request: NodeScanRequest,
    ) -> SourceResult<SourcePages> {
        provider.capabilities().base.validate()?;
        request.options.validate()?;
        let context = self.read_context(provider.clone())?;
        self.stats.lock().expect("source stats").scans += 1;
        Ok(self.pages(
            provider.scan(request, context)?,
            false,
            provider.name().to_owned(),
        ))
    }
    pub fn lookup_nodes(
        &mut self,
        provider: &Arc<dyn NodeSourceProvider>,
        request: NodeLookupRequest,
    ) -> SourceResult<SourcePages> {
        let capabilities = provider.capabilities();
        capabilities.base.validate()?;
        request.scan.options.validate()?;
        if !capabilities.lookup {
            return Err(SourceError::Unsupported("lookup".into()));
        }
        batch(&request.ids, capabilities.base.max_batch_size)?;
        let context = self.read_context(provider.clone())?;
        self.stats.lock().expect("source stats").lookups += 1;
        Ok(self.pages(
            provider.lookup(request, context)?,
            false,
            provider.name().to_owned(),
        ))
    }
    pub fn scan_links(
        &mut self,
        provider: &Arc<dyn LinkSourceProvider>,
        request: LinkScanRequest,
    ) -> SourceResult<SourcePages> {
        provider.capabilities().base.validate()?;
        request.options.validate()?;
        let context = self.read_context(provider.clone())?;
        self.stats.lock().expect("source stats").scans += 1;
        Ok(self.pages(
            provider.scan(request, context)?,
            true,
            provider.name().to_owned(),
        ))
    }
    pub fn expand_links(
        &mut self,
        provider: &Arc<dyn LinkSourceProvider>,
        request: LinkExpandRequest,
    ) -> SourceResult<SourcePages> {
        let capabilities = provider.capabilities();
        capabilities.base.validate()?;
        request.scan.options.validate()?;
        let supported = match request.side {
            EndpointSide::Source => capabilities.expand_source,
            EndpointSide::Target => capabilities.expand_target,
        };
        if !supported {
            return Err(SourceError::Unsupported("expand".into()));
        }
        batch(&request.ids, capabilities.base.max_batch_size)?;
        let context = self.read_context(provider.clone())?;
        self.stats.lock().expect("source stats").expansions += 1;
        Ok(self.pages(
            provider.expand(request, context)?,
            true,
            provider.name().to_owned(),
        ))
    }
    /// Close all opened reads even if one close fails. Explicit close reports
    /// the first failure; Drop provides best-effort cleanup during unwinding.
    pub fn close(&mut self) -> SourceResult<()> {
        if self.closed {
            return Ok(());
        }
        self.closed = true;
        self.signal.cancel();
        let mut failure = None;
        for (_, opened) in self.reads.drain() {
            if let Err(error) = (opened.close)() {
                if failure.is_none() {
                    failure = Some(error);
                }
            }
        }
        match failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}
impl Drop for SourceContext {
    fn drop(&mut self) {
        let _ = self.close();
    }
}
fn batch(ids: &[String], limit: Option<usize>) -> SourceResult<()> {
    if limit.is_some_and(|limit| ids.len() > limit) {
        return Err(SourceError::Request("request exceeds maxBatchSize".into()));
    }
    Ok(())
}
struct CheckedPages {
    pages: SourcePages,
    signal: CancellationToken,
    stats: Arc<Mutex<SourceStats>>,
    link: bool,
    name: String,
    finished: bool,
}
impl Iterator for CheckedPages {
    type Item = SourceResult<GDSDataFrame>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        if let Err(error) = self.signal.check() {
            self.finished = true;
            return Some(Err(error));
        }
        let result = match self.pages.next() {
            Some(result) => self.signal.check().and_then(|_| result).and_then(|frame| {
                validate(&frame, self.link, &self.name)?;
                Ok(frame)
            }),
            None => {
                self.finished = true;
                return None;
            }
        };
        if let Ok(frame) = &result {
            let mut stats = self.stats.lock().expect("source stats");
            stats.pages += 1;
            stats.rows += frame.row_count();
        } else {
            self.finished = true;
        }
        Some(result)
    }
}
fn validate(frame: &GDSDataFrame, link: bool, name: &str) -> SourceResult<()> {
    if frame.row_count() == 0 {
        return Ok(());
    } // Empty pages do not end iteration.
    let keys: &[&str] = if link {
        &["id", "source", "target"]
    } else {
        &["id"]
    };
    for key in keys {
        let column = frame
            .dataframe()
            .column(key)
            .map_err(|_| SourceError::Response(format!("{name}: missing `{key}`")))?;
        if column.dtype() != &DataType::String || column.null_count() > 0 {
            return Err(SourceError::Response(format!(
                "{name}: `{key}` must contain non-null string identities"
            )));
        }
    }
    Ok(())
}
