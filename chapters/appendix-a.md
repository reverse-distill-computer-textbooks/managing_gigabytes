# Appendix A. Reproduce the storage-to-query workflow

The book’s `mg` system demonstrates that retrieval is a pipeline. This companion describes what to verify at each stage; it does not bundle the original programs or claim native compatibility.

## A.1 Install reproducibly, not just successfully

For a historical build, pin the release and record the compiler, word size and platform. Use a separate environment and sample corpus so an experiment does not touch a personal archive. Test a known input and decode before interpreting performance. For a no-build comparison, use the original companion’s dependency-free [posting-list lab](../start.md#compressed-postings-lab); its format is intentionally different.

## A.2 Follow one small collection end to end

Give three documents these tokens: ID 1, “chip queue”; ID 2, “queue cache”; ID 3, “chip timing”. When you put “chip AND queue” through the index, expect ID 1 and only ID 1. Retrieve its original bytes as a separate check. A correct document ID is not proof that its stored payload was preserved.

## A.3 Define the corpus before creating the database

Record file order, document boundaries, normalization, and the meaning of a document ID. Build the collection and its matching index from the same manifest. Document renumbering creates a different index even if the contents are unchanged. Record bytes for the dictionary, postings, offsets and documents separately.

## A.4 Query against a direct, independent baseline

Compare Boolean sets against a simple scan with the same tokenization. For ranked retrieval, pin relevance judgments and scoring, and separate ties from meaningful ranking changes. Record startup cost and query latency separately; a small corpus cannot measure the behavior of a much bigger index.

## A.5 Treat arbitrary binary payloads separately

Preserving a file is different from extracting searchable text or features from it. Keep a byte hash for an archival payload and store the extracted representation separately. An opaque binary object may have retrievable metadata without any searchable body content.

## A.6 Match the image codec to the archival requirement

A black-and-white page calls for different modeling than a photograph. For a lossless experiment, decode and compare pixels, dimensions and metadata that matter. For a lossy experiment, report rate and a documented fidelity check; on text pages, confirm that punctuation and look-alike glyphs are still distinguishable.

**Review.** If you rebuild the inverted index after changing document order, can old compressed document offsets still be reused? **Answer:** Only with an explicit consistent mapping. An ID from the rebuilt index otherwise refers to an incompatible position in the old collection.
