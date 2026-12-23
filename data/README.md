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

The original recording is
https://noaa-cors-pds.s3.amazonaws.com/rinex/2026/300/gode/gode3000.26o.gz (5.7 MB).
