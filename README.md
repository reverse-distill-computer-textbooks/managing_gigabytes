# Managing Gigabytes: study guide

Independent companion to Ian H. Witten, Alistair Moffat and Timothy C. Bell, *Managing Gigabytes: Compressing and Indexing Documents and Images*, Van Nostrand Reinhold, 1994 first edition, ISBN 9780442018634, LCCN 93049066. This guide follows the [exact edition’s section-level contents](https://openlibrary.org/books/OL1436796M/Managing_gigabytes), with page links to the 1994 scan and chapter order corroborated by [Google Books](https://books.google.co.uk/books?id=q_9RAAAAMAAJ), not the 1999 second edition. Ten chapters and Appendix A retain all 81 numbered entries in that contents record. Explanations, diagrams, review questions and code are original; the [license](LICENSE) does not cover the textbook.

Start with [the study map and lab](start.md) or [chapter index](CHAPTERS.md).

## Read locally

```sh
python3 -m http.server 8000
```

Open http://localhost:8000/. One manifest drives the searchable reader and chapter index. The reader uses pinned CDN scripts. The [GitHub Pages address](https://reverse-distill-computer-textbooks.github.io/managing_gigabytes/) applies if deployed; this repository does not enable Pages.

## Run the lab

```sh
python3 examples/python/postings.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/rust/postings.rs -o /tmp/postings
/tmp/postings
rustc --edition=2021 --test examples/rust/postings.rs -o /tmp/postings-tests
/tmp/postings-tests
```

This is a small, explicitly framed educational format, not a decoder for the historical `mg` archive format or a production indexing benchmark.
