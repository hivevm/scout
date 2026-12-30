# Target scans every link for each link with a port that resolves to no interface

**Observed:** `Built::target` finds the link a link folds into by a scan of every link of the
reports. `Built::fold` calls it once for each link. A link whose ports all resolve returns
before the scan, so the cost is the links with a port that resolves to no interface times all
links. Where many reports name such ports, it grows with the square of the links. The load
test does not show it, since every port of its reports resolves: `finish` grew x2.12 and x2.26
between 5,000 and 10,000 devices. The session that worked ticket 03 of
docs/plan/load-2026-12-30/ named it on 2026-12-30.

A fix looks the links up by the port of their reporter.

**Where:** `Built::target` in `crates/mod-topology/src/lib.rs`.
