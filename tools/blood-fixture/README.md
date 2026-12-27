# blood-fixture

A Blood program that writes `tests/fixtures/blood-spellings.tsv` from the Blood reference, so the Rust tables can be checked against it.

To regenerate the fixture, check out blood-slugs at branch `feature/slugs-v1`, commit `5e2bdd68295502b49cee1bf4e861d81c5d95a048`, with Blood 0.0.24 installed. Then:

```sh
cp -r tools/blood-fixture /path/to/blood-slugs/fixture
cd /path/to/blood-slugs
sed -i 's/members: \["slugs", "cli"\]/members: ["slugs", "cli", "fixture"]/' workspace.blood
blood build fixture.main -o /tmp/blood-fixture
/tmp/blood-fixture > /path/to/rust-slugs/tests/fixtures/blood-spellings.tsv
```

CI does not run this; it only reads the committed fixture.
