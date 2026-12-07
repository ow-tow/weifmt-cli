# weifmt-cli

Print wei amounts as decimal ether strings without floats. Every value stays
an integer, so nothing is lost on the way in or out.

```console
$ cargo run --quiet -- 1234500000000000000
1.2345 ETH
```

Use `--decimals 0` to round to whole ethers, `--symbol ""` to drop the unit,
or `--parse 1.2345` to convert the other way. There are no dependencies, so
`cargo test` runs offline.

Rounding at zero decimals goes half up. Amounts above the u128 ceiling are
rejected with a message instead of wrapping around.
