# Start here

Store documents so you can reconstruct the ones you need, and separately store enough index structure to identify them without decompressing every page. A good design reports both costs: the compressed collection and its index, then retrieval latency at a stated workload.

## Select a path

- [Chapters 1–2](chapters/01.md) introduce the pipeline and the difference between modeling and coding text.
- [Chapters 3–5](chapters/03.md) trace compressed indexes, query processing and the memory needed to build indexes.
- [Chapters 6–8](chapters/06.md) distinguish photographs, bilevel pages, recurring glyphs and mixed documents.
- [Chapters 9–10](chapters/09.md) connect implementation measurements with the broader problem of access to growing collections. [Appendix A](chapters/appendix-a.md) maps the historical `mg` workflow onto a reproducible exercise.

## Compressed postings lab

![Sorted posting lists share IDs 3 and 130; compression uses positive differences within each list](images/posting-gaps.svg)

Run [Python](examples/python/postings.py) or [Rust](examples/rust/postings.rs), and inspect [the independent set oracle and malformed-frame tests](tests/test_postings.py). The left list `[2,3,130,400]` has gaps `[2,1,127,270]`. The format writes a four-byte big-endian count followed by canonical unsigned base-128 gaps. A gap of 270 needs two bytes; the continuation bit distinguishes the first from the second. Document IDs must be positive and strictly increasing.

The merge carries one current ID from each list. If those IDs differ, advancing the smaller one cannot skip a match, because all remaining IDs on the other side are larger. If they match, emit once and advance both. The demonstration returns `[3,130]`. The models validate the remainder of each frame even if no further matches are possible. This is an educational one-frame-at-a-time scan without posting blocks or skip pointers.

**Try it:** Increase all IDs by 1,000 while preserving relative order. Only the first gap changes. Then predict what happens to the gap distribution if you reorder documents by topic. The intersection remains the same documents under a consistent ID remapping, but the storage cost can change.
