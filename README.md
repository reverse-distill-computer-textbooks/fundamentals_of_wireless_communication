# Fundamentals of Wireless Communication: study guide

Original college-level study notes for **David Tse and Pramod Viswanath, Cambridge University Press, 2005** (ISBN 9780521845274). Start with the [reading path and labs](start.md) or the [chapter index](CHAPTERS.md).

The guide follows all ten chapters, both technical appendices, and all 225 numbered section headings in the [Cambridge print contents](https://assets.cambridge.org/97805218/45274/toc/9780521845274_toc.pdf). The [authors’ chapter PDFs](https://web.stanford.edu/~dntse/wireless_book.html) are useful alongside these notes. Headings here are paraphrased; section identifiers match the print edition. Worked examples, practice questions, diagrams and lab implementations are original.

## Read locally

From the repository root run `python3 -m http.server 8000` and open [http://localhost:8000](http://localhost:8000). The Markdown reader uses pinned CDN scripts for rendering and highlighting; the Markdown is also readable directly on GitHub. Intended [GitHub Pages URL](https://reverse-distill-computer-textbooks.github.io/fundamentals_of_wireless_communication/) (not deployed from this private repository).

## Run both lab pairs

Python 3.10+ and a Rust toolchain supporting edition 2021 are sufficient. These are offline models with no dependencies outside their standard libraries.

```sh
python3 -m unittest discover -s tests -v
for lab in prefix_channel water_filling; do
  python3 "examples/python/$lab.py"
  rustc --edition=2021 --test "examples/rust/$lab.rs" -o "/tmp/$lab-test"
  "/tmp/$lab-test"
  rustc --edition=2021 "examples/rust/$lab.rs" -o "/tmp/$lab-demo"
  "/tmp/$lab-demo"
done
```

Both ports check 2,400 cyclic-prefix impulse fixtures and compare 1,944 water-filling solutions to 865,080 candidate allocations. These checks validate the simplified examples, not performance on a real radio channel.

The [MIT license](LICENSE) covers original guide materials and code, not the textbook or third-party libraries. This companion is not affiliated with the authors or publisher.
