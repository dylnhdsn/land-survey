# Source and licence of the files `geodtest-*.json`

They hold 20 of the 10000 lines of `GeodTest-short.dat`, chosen to cover long, short, nearly antipodal, polar, meridional and equatorial lines. The number in the file name is the line.

- Source: C. F. F. Karney, *Test set for geodesics* (2010), doi 10.5281/zenodo.32156. The short file comes from the GeographicLib test data on SourceForge.
- Licence: CC0 1.0 Universal (public domain dedication), as the record of the set at Zenodo states.
- Of each line, latitudes, longitudes, azimuth at the start, distance and reduced length were taken over; the numbers are rounded to doubles, nothing else was changed.

The whole file stays in the samples folder (`docs/dev/SAMPLES.md`); the test `published_test_set` runs all its lines.
