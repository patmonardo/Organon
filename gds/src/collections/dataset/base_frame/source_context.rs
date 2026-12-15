//! FQ SourceContext: query-scoped snapshots, cancellation and page validation.
//! Adapted from Microsoft FlowQuery; MIT notice: ../node/FLOWQUERY-LICENSE.

use super::{bindings::Bindings, source_provider::*};
use crate::collections::dataframe::{pl::DataType, GDSDataFrame};
use std::{
    collections::{HashMap, HashSet},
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
    pub(super) bindings: Bindings,
    pub(super) capture: bool,
    pub(super) virtual_rows: HashMap<usize, HashMap<String, Arc<super::compute::RowProvenance>>>,
    max_batch_size: Option<std::num::NonZeroUsize>,
    signal: CancellationToken,
    reads: HashMap<usize, OpenedReadContext>,
    active_statements: HashSet<usize>,
    stats: Arc<Mutex<SourceStats>>,
    closed: bool,
}
/// Lend a caller's registry to one execution, including nested provider reads.
/// Restore it on every exit, preserving completed LET operations on failure.
pub(super) struct BindingScope<'a> {
    pub context: SourceContext,
    caller: &'a mut Bindings,
}
impl Drop for BindingScope<'_> {
    fn drop(&mut self) {
        std::mem::swap(&mut self.context.bindings, self.caller);
    }
}

impl SourceContext {
    pub(super) fn with_bindings(mut self, caller: &mut Bindings) -> BindingScope<'_> {
        self.bindings = std::mem::take(caller);
        BindingScope {
            context: self,
            caller,
        }
    }

    pub(super) fn for_run(signal: &CancellationToken) -> Self {
        let mut context = Self::default();
        context.signal = signal.child();
        context
    }
    /// Like FQ Let.run, save evidence even if only a later LOAD asks for it.
    pub(super) fn capture_binding<T>(
        &mut self,
        run: impl FnOnce(&mut Self) -> SourceResult<T>,
    ) -> SourceResult<T> {
        let previous = std::mem::replace(&mut self.capture, true);
        let result = run(self);
        self.capture = previous;
        result
    }
    pub(super) fn with_statement<T>(
        &mut self,
        key: usize,
        run: impl FnOnce(&mut Self) -> SourceResult<T>,
    ) -> SourceResult<T> {
        if !self.active_statements.insert(key) {
            return Err(SourceError::Request("cyclic virtual statement".into()));
        }
        let result = run(self);
        self.active_statements.remove(&key);
        result
    }
    pub fn set_max_batch_size(&mut self, size: usize) -> SourceResult<()> {
        let size = std::num::NonZeroUsize::new(size)
            .ok_or_else(|| SourceError::Request("maxBatchSize must be positive".into()))?;
        self.max_batch_size = Some(size);
        Ok(())
    }

    /// FlowQuery defaults to 100 IDs, subject to a smaller provider limit.
    pub fn max_batch_size(&self) -> usize {
        self.max_batch_size.map_or(100, std::num::NonZeroUsize::get)
    }
    pub(super) fn batch_size(&self, provider_limit: Option<usize>) -> usize {
        provider_limit.map_or(self.max_batch_size(), |limit| {
            limit.min(self.max_batch_size())
        })
    }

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
        // Opening can block. Register cleanup before honoring a stop during open.
        self.signal.check()?;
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
        let pages = provider.scan_in_context(request, context, self)?;
        Ok(self.pages(pages, false, provider.name().to_owned()))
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
        batch(
            &request.ids,
            self.batch_size(capabilities.base.max_batch_size),
        )?;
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
        let pages = provider.scan_in_context(request, context, self)?;
        Ok(self.pages(pages, true, provider.name().to_owned()))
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
        batch(
            &request.ids,
            self.batch_size(capabilities.base.max_batch_size),
        )?;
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
fn batch(ids: &[String], limit: usize) -> SourceResult<()> {
    if ids.len() > limit {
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
        // A provider can observe cancellation and return EOF. Treating that
        // as success would publish the pages already received as a full table.
        let page = self.pages.next();
        let result = match self.signal.check().and_then(|_| page.transpose()) {
            Ok(Some(frame)) => validate(&frame, self.link, &self.name).map(|_| frame),
            Err(error) => Err(error),
            Ok(None) => {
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
