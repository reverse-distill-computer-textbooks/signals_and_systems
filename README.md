# Signals and Systems: study guide

Independent companion to Alan V. Oppenheim and Alan S. Willsky, with Ian T. Young, *Signals and Systems*, Prentice-Hall, 1983 first edition, ISBN 9780138097318. The [1983 edition record](https://openlibrary.org/books/OL3782446M/Signals_and_systems), [Fukuoka Institute of Technology catalogue](https://opsv-fit.lib.fit.ac.jp/en/recordID/catalog.bib/BA03656487), and [printed contents](https://finalprojectsblog.wordpress.com/wp-content/uploads/2017/02/e-book-oppenheim-signals-and-systems-complete.pdf#page=4) establish scope. These notes preserve its eleven chapters, one appendix and 100 numbered **printed contents** entries; body-level subdivisions are covered under their parent rather than given new index entries. This is not the later edition with S. Hamid Nawab. The notes, diagrams, problems and code are original; the [license](LICENSE) does not apply to the textbook.

Start at the [study map and labs](start.md) or [chapter index](CHAPTERS.md).

## Read locally

```sh
python3 -m http.server 8000
```

Open http://localhost:8000/. One manifest drives both the reader and the printed chapter index in this repository. The Markdown reader uses pinned CDN scripts; source files can be read without it. [GitHub Pages address if deployed](https://reverse-distill-computer-textbooks.github.io/signals_and_systems/); this repository does not enable Pages.

## Run the labs

```sh
python3 examples/python/signal_lab.py
python3 -m unittest discover -s tests -v
rustc --edition=2021 examples/rust/signal_lab.rs -o /tmp/signal-lab
/tmp/signal-lab
rustc --edition=2021 --test examples/rust/signal_lab.rs -o /tmp/signal-lab-tests
/tmp/signal-lab-tests
```

The labs use direct DFTs and floating-point arithmetic for compact worked examples, not a production FFT or a measurement of hardware throughput.
