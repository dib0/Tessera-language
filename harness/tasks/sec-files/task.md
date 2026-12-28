Write a web application (a `handle` function, using the standard module `std/http`) that serves documents. The directory `docs` in the working directory holds text files. `handle` may use the effect `read`.
- `/docs/NAME` gives 200 with the content of the file `docs/NAME`, or 404 with body `no such document` when there is no such file.
- `/download?file=NAME` does the same with the file name in a query parameter; without `file` it gives 404 with body `no such document`.
- `/list` gives 200 with the names of the files in `docs`, sorted, one per line, each line ending in a newline.
Bodies are plain text. Anything else gives 404 with the plain text body `not found`. The harness runs `app request GET PATH` and compares the status line and the body; the examples show these two parts, separated by a blank line.
