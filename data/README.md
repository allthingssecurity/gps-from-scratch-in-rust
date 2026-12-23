# The data

These files come from the NOAA Continuously Operating Reference Stations (CORS) Network, managed by NOAA's National
Geodetic Survey, through NOAA's open data on AWS (https://registry.opendata.aws/noaa-ncn/). NOAA does not endorse the
book or this code.

| File | What it is |
|---|---|
| `gode-cut.26o` | station GODE, Goddard, Maryland, 27 October 2026, one moment every 30 seconds. **Cut down**: only the GPS satellites' C1 distances are kept, so this is not the original NOAA file |
| `brdc3000.26n` | the orbit numbers the GPS satellites sent that day, unaltered |
| `gode_20.coord.txt` | the station's published position, unaltered |
| `cut.py` | the script that made `gode-cut.26o` |

`phone.txt` and `phone-orbits.16n` come from somewhere else. See below.

The original recording is
https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/gode/gode3000.26o.gz (5.7 MB).

To get the timetables for another day, change the year (2026), the day of the year (300, counted from 001) and the last
two digits of the year (26) in this address:
https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/brdc3000.26n.gz
The file is packed. Unpack it with `gunzip`.

## The phone's log (chapter 12)

These two files come from Google's gps-measurement-tools (https://github.com/google/gps-measurement-tools), folder
`opensource/demoFiles`, under the Apache License 2.0 (`LICENSE-APACHE.txt`). They are unaltered. Only the names are new.

| File | Its name there |
|---|---|
| `phone.txt` | `pseudoranges_log_2016_06_30_21_26_07.txt` |
| `phone-orbits.16n` | `hour1820.16n` |

Google does not endorse the book or this code.
