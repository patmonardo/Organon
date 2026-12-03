//! Speculative translation of OpenTheory's src/Article.sig and src/Article.sml.
//! The public Article API follows the signature. ArticleBackend supplies the
//! operations that the SML structure imports from other modules.

// Original Article source copyright (c) 2004 Joe Leslie-Hurd.
// Copyright (c) 2012 Joe Leslie-Hurd
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to deal
// in the Software without restriction, including without limitation the rights
// to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
// copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
// OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN
// THE SOFTWARE.

const FILE_EXTENSION: &str = "art";

// These helpers follow the Unix SML Basis path operations.
pub fn mk_filename(base: &str) -> String {
    format!("{base}.{FILE_EXTENSION}")
}

pub fn dest_filename(filename: &str) -> Option<&str> {
    let (base, extension) = split_base_ext(file_name(filename));
    (extension == Some(FILE_EXTENSION)).then_some(base)
}

pub fn is_filename(filename: &str) -> bool {
    dest_filename(filename).is_some()
}

pub fn normalize_filename(filename: &str) -> String {
    let (base, _) = split_base_ext(file_name(filename));
    mk_filename(base)
}

fn file_name(path: &str) -> &str {
    path.rsplit_once('/').map_or(path, |(_, file)| file)
}

fn split_base_ext(file: &str) -> (&str, Option<&str>) {
    match file.rsplit_once('.') {
        Some((base, ext)) if !base.is_empty() && !ext.is_empty() => (base, Some(ext)),
        _ => (file, None),
    }
}

/// The operations Article.sml delegates to its neighboring modules.
pub trait ArticleBackend: Sized {
    type ObjectThms;
    type Thms;
    type Inference;
    type Summary;
    type SymbolSet;
    type Export;
    type Interpretation;
    type Version;
    type Error;

    // ObjectThms
    fn empty_object_thms(&self, savable: bool) -> Self::ObjectThms;
    fn thms<'a>(&self, objects: &'a Self::ObjectThms) -> &'a Self::Thms;
    fn union_object_thms(
        &self,
        left: &Self::ObjectThms,
        right: &Self::ObjectThms,
    ) -> Self::ObjectThms;
    fn object_thms_from_export(&self, export: Self::Export) -> Self::ObjectThms;
    fn export_from_object_thms(&self, objects: &Self::ObjectThms) -> Self::Export;

    // Inference and Summary
    fn empty_inference(&self) -> Self::Inference;
    fn summary_from_thms(&self, thms: &Self::Thms) -> Self::Summary;

    // ObjectRead
    fn execute_text_file(
        &self,
        filename: &str,
        import: &Self::ObjectThms,
        interpretation: &Self::Interpretation,
        savable: bool,
    ) -> Result<ReadState<Self>, Self::Error>;

    // ObjectExport and SymbolSet. None keeps the current export at that step.
    fn proof_symbols(&self, export: &Self::Export) -> Self::SymbolSet;
    fn eliminate_unwanted(&self, export: &Self::Export) -> Option<Self::Export>;
    fn clear_local_names(&self, export: &Self::Export) -> Option<Self::Export>;
    fn skip_definitions(&self, export: &Self::Export) -> Option<Self::Export>;
    fn set_version(&self, version: &Self::Version, export: &Self::Export) -> Option<Self::Export>;
    fn compress(&self, export: &Self::Export) -> Option<Self::Export>;
    fn warn_clashing(&self, symbols: &Self::SymbolSet);

    // ObjectWrite
    fn write_text_file(
        &self,
        version: &Self::Version,
        export: &Self::Export,
        filename: &str,
    ) -> Result<(), Self::Error>;
}

/// Article data and summaries, usable before an article writer is available.
pub trait ArticleCore: Sized {
    type ObjectThms;
    type Thms;
    type Inference;
    type Summary;
    type Interpretation;

    fn empty_object_thms(&self, savable: bool) -> Self::ObjectThms;
    fn thms<'a>(&self, objects: &'a Self::ObjectThms) -> &'a Self::Thms;
    fn union_object_thms(
        &self,
        left: &Self::ObjectThms,
        right: &Self::ObjectThms,
    ) -> Self::ObjectThms;
    fn empty_inference(&self) -> Self::Inference;
    fn summary_from_thms(&self, thms: &Self::Thms) -> Self::Summary;
}

impl<B: ArticleBackend> ArticleCore for B {
    type ObjectThms = B::ObjectThms;
    type Thms = B::Thms;
    type Inference = B::Inference;
    type Summary = B::Summary;
    type Interpretation = B::Interpretation;

    fn empty_object_thms(&self, savable: bool) -> Self::ObjectThms {
        ArticleBackend::empty_object_thms(self, savable)
    }

    fn thms<'a>(&self, objects: &'a Self::ObjectThms) -> &'a Self::Thms {
        ArticleBackend::thms(self, objects)
    }

    fn union_object_thms(
        &self,
        left: &Self::ObjectThms,
        right: &Self::ObjectThms,
    ) -> Self::ObjectThms {
        ArticleBackend::union_object_thms(self, left, right)
    }

    fn empty_inference(&self) -> Self::Inference {
        ArticleBackend::empty_inference(self)
    }

    fn summary_from_thms(&self, thms: &Self::Thms) -> Self::Summary {
        ArticleBackend::summary_from_thms(self, thms)
    }
}

/// The four observations Article makes of the ObjectRead state.
pub struct ReadState<B: ArticleBackend> {
    pub stack_size: usize,
    pub dict_size: usize,
    pub inference: B::Inference,
    pub export: B::Export,
}

pub struct ReadOptions<'a, B: ArticleBackend> {
    pub savable: bool,
    pub import: &'a Article<B>,
    pub interpretation: &'a B::Interpretation,
    pub filename: &'a str,
}

pub struct WriteOptions<'a, B: ArticleBackend> {
    pub version: &'a B::Version,
    pub clear_local_names: bool,
    pub skip_definitions: bool,
    pub filename: &'a str,
}

// Private fields mirror the opaque article type in Article.sig.
pub struct Article<B: ArticleCore> {
    savable: bool,
    objects: B::ObjectThms,
    inference: B::Inference,
}

impl<B: ArticleCore> Article<B> {
    pub(crate) fn from_parts(
        savable: bool,
        objects: B::ObjectThms,
        inference: B::Inference,
    ) -> Self {
        Self {
            savable,
            objects,
            inference,
        }
    }

    pub fn empty(backend: &B) -> Self {
        Self {
            savable: true,
            objects: backend.empty_object_thms(true),
            inference: backend.empty_inference(),
        }
    }

    pub fn thms(&self, backend: &B) -> &B::Thms {
        backend.thms(&self.objects)
    }

    pub fn inference(&self) -> &B::Inference {
        &self.inference
    }

    pub fn savable(&self) -> bool {
        self.savable
    }

    pub fn union(&self, backend: &B, right: &Self) -> Self {
        Self {
            savable: self.savable && right.savable,
            objects: backend.union_object_thms(&self.objects, &right.objects),
            inference: backend.empty_inference(),
        }
    }

    pub fn union_list<'a>(backend: &B, articles: impl IntoIterator<Item = &'a Self>) -> Self
    where
        Self: 'a,
    {
        articles
            .into_iter()
            .fold(Self::empty(backend), |left, right| {
                left.union(backend, right)
            })
    }

    pub fn summary(&self, backend: &B) -> B::Summary {
        backend.summary_from_thms(self.thms(backend))
    }
}

impl<B: ArticleBackend> Article<B> {
    pub fn symbols(&self, backend: &B) -> B::SymbolSet {
        let export = backend.export_from_object_thms(&self.objects);
        backend.proof_symbols(&export)
    }

    pub fn from_text_file(backend: &B, options: ReadOptions<'_, B>) -> Result<Self, B::Error> {
        let ReadOptions {
            savable,
            import,
            interpretation,
            filename,
        } = options;
        let state =
            backend.execute_text_file(filename, &import.objects, interpretation, savable)?;

        warn_leftovers(state.stack_size, "on the stack", filename);
        warn_leftovers(state.dict_size, "in the dictionary", filename);

        Ok(Self::from_parts(
            savable,
            backend.object_thms_from_export(state.export),
            state.inference,
        ))
    }

    pub fn to_text_file(&self, backend: &B, options: WriteOptions<'_, B>) -> Result<(), B::Error> {
        let WriteOptions {
            version,
            clear_local_names,
            skip_definitions,
            filename,
        } = options;
        let export = backend.export_from_object_thms(&self.objects);
        let mut export = backend.eliminate_unwanted(&export).unwrap_or(export);

        if clear_local_names {
            export = backend.clear_local_names(&export).unwrap_or(export);
        }
        if skip_definitions {
            export = backend.skip_definitions(&export).unwrap_or(export);
        }

        let export = backend.set_version(version, &export).unwrap_or(export);
        let export = backend.compress(&export).unwrap_or(export);
        backend.warn_clashing(&backend.proof_symbols(&export));
        backend.write_text_file(version, &export, filename)
    }
}

fn warn_leftovers(count: usize, location: &str, filename: &str) {
    if count != 0 {
        let noun = if count == 1 { "object" } else { "objects" };
        eprintln!("WARNING: {count} {noun} left {location} by {filename}");
    }
}
