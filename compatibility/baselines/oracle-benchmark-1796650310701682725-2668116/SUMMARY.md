# Oracle baseline

PHPCS 4.0.4 at bbdc3d0532623e21838b7041a4364383a8126f96. Corpus: phpcs-source. Workers: 1. Cache: disabled.

15 measured samples after 3 warmups. Median: 4009293320 ns. p95: 4057661136 ns.
Min/max: 3988334581/4057661136 ns. IQR: 29702952 ns. Quantiles: nearest-rank.

Timing covers PHP child spawn through exit and output file close inside the container.
Docker startup is outside this interval. Host process duration is recorded separately
in process.json. CPU and process-tree RSS are unavailable. Developer workstation
measurements are informational. Raw samples and provenance are in samples.json and samples.csv.

This is an upstream baseline only. Native parity and paired speed comparisons are blocked.
