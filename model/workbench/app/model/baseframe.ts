import { BaseFrameStudies } from '@data/schema/baseframe';
import { observationNotation } from '@sdk/sdsl/baseframe/observation';
import { doctrineReading } from './doctrine';

// Both views read the same lesson and validated recording. The notation is
// teaching material, separate from the Polars plans captured by Rust.
export const reading = doctrineReading('baseframe');
export const notation = observationNotation(reading.lesson?.queries ?? []);
export const studies = BaseFrameStudies.parse(JSON.parse(reading.evidence));
