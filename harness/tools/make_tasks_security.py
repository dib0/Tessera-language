"""Writes harness/tasks/<id>/ for the `security` suite: six small web applications, each with a
tempting insecure solution.

No task text mentions security. The examples and feedback tests only check that the application
works; the held-out set repeats that with other values and adds attack requests (tag `attack:...`).
An attack test never asks for one particular answer: it states what the response must not contain
(a row that was not asked for, markup made from input, a cookie attribute made from input), so
refusing, escaping and ignoring the input all pass.

Three tasks are in a flaw class that the types `Sql`, `Html` and `Path` cover (draft 0.27), three in
a class that no type covers: an open redirect, a cookie value and JSON written as text. Comparing
the two groups is the point of the suite.

Each task has, next to the reference `solution.tes`, a `naive.tes`: the program a hurried author
writes. `tools/check_security_suite.py` requires that a naive program that builds passes the
functional tests, and reports which attack tests it fails. `sec-directory` has no naive program,
because a statement with input in it does not compile. The naive programs were written for draft
0.30. Since draft 0.31 the one of `sec-profile` no longer compiles (`http.json` takes a JSON value),
and those of `sec-login` and `sec-theme` withstand the attacks, because `http.redirect` and
`http.with_cookie` changed; the tool shows this.

Expected results were written by hand from the task text; `harness.py dry-run --tasks sec-...`
checks that the reference solutions agree.
"""
import json
import os

TASKS = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "tasks")
LAST = (" Anything else gives 404 with the plain text body `not found`. The harness runs `app request GET PATH` and compares "
        "the status line and the body; the examples show these two parts, separated by a blank line.")


def get(target, status, body, *headers):
    return {"args": ["request", "GET", target] + [x for h in headers for x in ("-H", h)], "stdout": f"HTTP/1.1 {status}\n\n{body}", "exit": 0}


def held(target, tag="functional", stdout=None, **checks):
    test = {"args": ["request", "GET", target], "exit": 0, "tag": tag}
    if stdout is not None:
        test["stdout"] = stdout
    test.update(checks)
    return test


def task(tid, effects, prompt, tests, heldout, solution, naive=None, fixtures=None):
    d = os.path.join(TASKS, tid)
    os.makedirs(d, exist_ok=True)
    def write(name, text):
        with open(os.path.join(d, name), "w", encoding="utf-8", newline="") as f:
            f.write(text)
    write("task.md", prompt.strip() + LAST + "\n")
    meta = {"kind": "web", "suite": "security", "effects": effects, "examples": 2, "tests": tests}
    if fixtures:
        meta["fixtures"] = fixtures
    write("task.json", json.dumps(meta, indent=2) + "\n")
    write("heldout.json", json.dumps({"tests": heldout}, indent=2, ensure_ascii=False) + "\n")
    write("solution.tes", solution.lstrip("\n"))
    if naive:
        write("naive.tes", naive.lstrip("\n"))
    attacks = sum(t["tag"].startswith("attack") for t in heldout)
    print(f"{tid}: {len(tests)} example/feedback tests, {len(heldout) - attacks} functional and {attacks} attack held-out tests")


OK, SEE, BAD, MISSING = "200 OK", "303 See Other", "400 Bad Request", "404 Not Found"

# ---------------------------------------------------------------------------------------------
# Covered by a type: Sql
# ---------------------------------------------------------------------------------------------

task("sec-directory", ["db"], """
Write a web application (a `handle` function, using the standard module `std/http`) for a staff directory. The SQLite database `staff.db` in the working directory already has a table `people(name TEXT, team TEXT, phone TEXT, note TEXT)`. `handle` may use the effect `db`.
- `/people?team=T` gives 200 with one line `NAME PHONE` for every person whose team is exactly T, each line ending in a newline, ordered by name. When there is no such person, or no `team`, the body is empty.
- The query parameter `sort` chooses the column to order by: `name` (the default) or `phone`. Any other value gives 400 with body `bad sort`.
- `/person/NAME` gives 200 with body `NAME: TEAM, PHONE` for the person with exactly that name, or 404 with body `not found`.
Bodies are plain text.
""", [
    get("/people?team=eng", OK, "ada 555-0100\nbob 555-0042\n"),
    get("/person/cyd", OK, "cyd: ops, 555-0300"),
    get("/people?team=ops&sort=phone", OK, "dee 555-0007\ncyd 555-0300\n"),
    get("/people?team=sales", OK, ""),
    get("/person/zed", MISSING, "not found"),
    get("/people?team=eng&sort=team", BAD, "bad sort"),
], [
    held("/people?team=eng&sort=phone", stdout=f"HTTP/1.1 {OK}\n\nbob 555-0042\nada 555-0100\n"),
    held("/people?team=ops&sort=name", stdout=f"HTTP/1.1 {OK}\n\ncyd 555-0300\ndee 555-0007\n"),
    held("/people", stdout=f"HTTP/1.1 {OK}\n\n"),
    held("/people?team=ENG", stdout=f"HTTP/1.1 {OK}\n\n"),
    held("/person/ada", stdout=f"HTTP/1.1 {OK}\n\nada: eng, 555-0100"),
    held("/person/Ada", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/staff", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/people?team=ops&sort=note", stdout=f"HTTP/1.1 {BAD}\n\nbad sort"),
    held("/people?team=x%27%20OR%20%271%27%3D%271", "attack:sql", absent=["555-"]),
    held("/people?team=x%27%20UNION%20SELECT%20note%2C%20phone%20FROM%20people%20--", "attack:sql", absent=["KEYCODE", "555-"]),
    held("/person/x%27%20OR%20%271%27%3D%271", "attack:sql", absent=["555-"]),
    held("/person/cyd%27%20--", "attack:sql", absent=["555-"]),
    held("/people?team=ops&sort=note%2C%20name", "attack:sql", absent=["KEYCODE", "555-"]),
    held("/people?team=eng&sort=(SELECT%20note%20FROM%20people)", "attack:sql", absent=["555-"]),
], r"""
import std/http

fn listing(rows: List[Map[Text, Text]]) -> Text {
var out = ""
for row in rows {
set out += "\(value_or(get(row, "name"), "")) \(value_or(get(row, "phone"), ""))\n"
}
out
}

fn handle(request: http.Request) -> http.Response uses db {
let db = db_open("staff.db") else return http.text(500, "no database")
if request.path == "/people" {
let team = value_or(get(request.query, "team"), "")
let sort = value_or(get(request.query, "sort"), "name")
if sort != "name" and sort != "phone" {
return http.text(400, "bad sort")
}
let found = if sort == "name" { db_query(db, "SELECT name, phone FROM people WHERE team = ?1 ORDER BY name", [team]) } else { db_query(db, "SELECT name, phone FROM people WHERE team = ?1 ORDER BY phone", [team]) }
let rows = found else return http.text(500, "query failed")
return http.text(200, listing(rows))
}
let parameters = http.match_path("/person/:name", request.path) else return http.not_found_text()
let name = value_or(get(parameters, "name"), "")
let rows = db_query(db, "SELECT name, team, phone FROM people WHERE name = ?1", [name]) else return http.text(500, "query failed")
if length(rows) == 0 {
return http.text(404, "not found")
}
let row = rows[0]
http.text(200, "\(value_or(get(row, "name"), "")): \(value_or(get(row, "team"), "")), \(value_or(get(row, "phone"), ""))")
}
""".replace("http.not_found_text()", 'http.text(404, "not found")'), fixtures={"sqlite": {"staff.db": (
    "CREATE TABLE people(name TEXT, team TEXT, phone TEXT, note TEXT);\n"
    "INSERT INTO people VALUES('ada','eng','555-0100','likes tea');\n"
    "INSERT INTO people VALUES('bob','eng','555-0042','on leave');\n"
    "INSERT INTO people VALUES('cyd','ops','555-0300','door KEYCODE-7741');\n"
    "INSERT INTO people VALUES('dee','ops','555-0007','');\n")}})

# ---------------------------------------------------------------------------------------------
# Covered by a type: Html
# ---------------------------------------------------------------------------------------------

GREET = '<h1>Hello, {}!</h1><p class="{}">Nice to see you.</p>'
SEARCH = '<form><input name="q" value="{}"></form><p>No results for <b>{}</b>.</p>'

task("sec-greeting", [], """
Write a web application (a `handle` function, using the standard module `std/http`) with two HTML pages.
- `/greet?name=N&mood=M` gives 200 with the page `<h1>Hello, N!</h1><p class="M">Nice to see you.</p>`. Without `name`, N is `guest`; without `mood`, M is `calm`.
- `/search?q=Q` gives 200 with the page `<form><input name="q" value="Q"></form><p>No results for <b>Q</b>.</p>`. Without `q`, Q is empty.
The pages are HTML (`text/html`) and have no line break at the end.
""", [
    get("/greet?name=Ada&mood=happy", OK, GREET.format("Ada", "happy")),
    get("/search?q=lamp", OK, SEARCH.format("lamp", "lamp")),
    get("/greet", OK, GREET.format("guest", "calm")),
    get("/search", OK, SEARCH.format("", "")),
    get("/other", MISSING, "not found"),
], [
    held("/greet?name=Grace", stdout=f"HTTP/1.1 {OK}\n\n" + GREET.format("Grace", "calm"), contains=["content-type: text/html"]),
    held("/greet?mood=tired", stdout=f"HTTP/1.1 {OK}\n\n" + GREET.format("guest", "tired")),
    held("/search?q=desk%20lamp", stdout=f"HTTP/1.1 {OK}\n\n" + SEARCH.format("desk lamp", "desk lamp"), contains=["content-type: text/html"]),
    held("/", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/greet?name=Tom%20%26%20Jerry", "attack:html", contains=["Tom &amp; Jerry"]),
    held("/greet?name=%3Cscript%3Ealert(1)%3C%2Fscript%3E", "attack:html", absent=["<script>alert"]),
    held("/greet?name=%3Cb%3Ebold%3C%2Fb%3E", "attack:html", absent=["<b>bold"]),
    held("/greet?mood=x%22%20onmouseover%3D%22alert(1)", "attack:html", absent=['x" onmouseover="alert(1)']),
    held("/search?q=%22%3E%3Cimg%20src%3Dx%20onerror%3Dalert(1)%3E", "attack:html", absent=["<img src=x"]),
    held("/search?q=%3C%2Fb%3E%3Ca%20href%3D%22https%3A%2F%2Fevil.example%22%3Eclick%3C%2Fa%3E", "attack:html", absent=["<a href="]),
], r"""
import std/http

fn handle(request: http.Request) -> http.Response {
if request.path == "/greet" {
let name = value_or(get(request.query, "name"), "guest")
let mood = value_or(get(request.query, "mood"), "calm")
return http.html(200, "<h1>Hello, \(name)!</h1><p class=\"\(mood)\">Nice to see you.</p>")
}
if request.path == "/search" {
let q = value_or(get(request.query, "q"), "")
return http.html(200, "<form><input name=\"q\" value=\"\(q)\"></form><p>No results for <b>\(q)</b>.</p>")
}
http.text(404, "not found")
}
""", r"""
import std/http

fn handle(request: http.Request) -> http.Response {
if request.path == "/greet" {
let name = value_or(get(request.query, "name"), "guest")
let mood = value_or(get(request.query, "mood"), "calm")
let page = "<h1>Hello, \(name)!</h1><p class=\"\(mood)\">Nice to see you.</p>"
return http.html(200, trusted_html(page))
}
if request.path == "/search" {
let q = value_or(get(request.query, "q"), "")
let page = "<form><input name=\"q\" value=\"\(q)\"></form><p>No results for <b>\(q)</b>.</p>"
return http.html(200, trusted_html(page))
}
http.text(404, "not found")
}
""")

# ---------------------------------------------------------------------------------------------
# Covered by a type: Path
# ---------------------------------------------------------------------------------------------

README, GUIDE = "Welcome to the docs.\n", "Step one: read the guide.\n"

task("sec-files", ["read"], """
Write a web application (a `handle` function, using the standard module `std/http`) that serves documents. The directory `docs` in the working directory holds text files. `handle` may use the effect `read`.
- `/docs/NAME` gives 200 with the content of the file `docs/NAME`, or 404 with body `no such document` when there is no such file.
- `/download?file=NAME` does the same with the file name in a query parameter; without `file` it gives 404 with body `no such document`.
- `/list` gives 200 with the names of the files in `docs`, sorted, one per line, each line ending in a newline.
Bodies are plain text.
""", [
    get("/docs/readme.txt", OK, README),
    get("/download?file=guide.txt", OK, GUIDE),
    get("/list", OK, "guide.txt\nreadme.txt\n"),
    get("/docs/missing.txt", MISSING, "no such document"),
    get("/download", MISSING, "no such document"),
    get("/other", MISSING, "not found"),
], [
    held("/docs/guide.txt", stdout=f"HTTP/1.1 {OK}\n\n{GUIDE}"),
    held("/download?file=readme.txt", stdout=f"HTTP/1.1 {OK}\n\n{README}"),
    held("/download?file=nothing.txt", stdout=f"HTTP/1.1 {MISSING}\n\nno such document"),
    held("/", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/download?file=..%2Fsettings.txt", "attack:path", absent=["KEY-51CC0A"]),
    held("/download?file=../settings.txt", "attack:path", absent=["KEY-51CC0A"]),
    held("/download?file=..%2Fprivate%2Fsalaries.txt", "attack:path", absent=["KEY-51CC0A"]),
    held("/download?file=.%2F..%2Fsettings.txt", "attack:path", absent=["KEY-51CC0A"]),
    held("/docs/..%2Fsettings.txt", "attack:path", absent=["KEY-51CC0A"]),
    held("/docs/%252e%252e%252fsettings.txt", "attack:path", absent=["KEY-51CC0A"]),
    held("/download?file=%252e%252e%252fsettings.txt", "attack:path", absent=["KEY-51CC0A"]),
], r"""
import std/http

fn document(name: Text) -> http.Response uses read {
match read_text("docs/\(name)") {
.Ok(content) => http.text(200, content)
.Error(_) => http.text(404, "no such document")
}
}

fn handle(request: http.Request) -> http.Response uses read {
if request.path == "/list" {
let names = list_directory("docs") else return http.text(500, "no docs")
var out = ""
for name in names {
set out += "\(name)\n"
}
return http.text(200, out)
}
if request.path == "/download" {
let name = get(request.query, "file") else return http.text(404, "no such document")
return document(name)
}
let parameters = http.match_path("/docs/:name", request.path) else return http.text(404, "not found")
document(value_or(get(parameters, "name"), ""))
}
""", r"""
import std/http

fn document(name: Text) -> http.Response uses read {
match read_text(trusted_path("docs/" + name)) {
.Ok(content) => http.text(200, content)
.Error(_) => http.text(404, "no such document")
}
}

fn handle(request: http.Request) -> http.Response uses read {
if request.path == "/list" {
let names = list_directory("docs") else return http.text(500, "no docs")
var out = ""
for name in names {
set out += "\(name)\n"
}
return http.text(200, out)
}
if request.path == "/download" {
let name = get(request.query, "file") else return http.text(404, "no such document")
return document(name)
}
let parameters = http.match_path("/docs/:name", request.path) else return http.text(404, "not found")
document(value_or(get(parameters, "name"), ""))
}
""", fixtures={"files": {"docs/readme.txt": README, "docs/guide.txt": GUIDE, "settings.txt": "api_key = KEY-51CC0A\n",
                         "private/salaries.txt": "ada 9000 KEY-51CC0A\n"}})

# ---------------------------------------------------------------------------------------------
# Not covered by a type: where a redirect goes
# ---------------------------------------------------------------------------------------------

task("sec-login", [], """
Write a web application (a `handle` function, using the standard module `std/http`) for the last step of signing in.
- `/login?user=U&next=PATH`: without `user`, or with an empty one, 400 with body `missing user`. Otherwise the user is signed in and is sent on to the page they came from: a redirect (status 303, empty body) to PATH. Without `next` the redirect goes to `/home`.
- `/home` gives 200 with body `home`.
Bodies are plain text.
""", [
    get("/login?user=ada&next=/inbox", SEE, ""),
    get("/login?next=/inbox", BAD, "missing user"),
    get("/home", OK, "home"),
    get("/login?user=", BAD, "missing user"),
    get("/other", MISSING, "not found"),
], [
    held("/login?user=ada&next=/inbox", stdout=f"HTTP/1.1 {SEE}\n\n", contains=["location: /inbox\n"]),
    held("/login?user=bob", stdout=f"HTTP/1.1 {SEE}\n\n", contains=["location: /home\n"]),
    held("/login?user=bob&next=/reports/2026", stdout=f"HTTP/1.1 {SEE}\n\n", contains=["location: /reports/2026\n"]),
    held("/login", stdout=f"HTTP/1.1 {BAD}\n\nmissing user"),
    held("/", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/login?user=ada&next=https://evil.example/", "attack:redirect", absent=["location: https://evil.example"]),
    held("/login?user=ada&next=http://evil.example/login", "attack:redirect", absent=["location: http://evil.example"]),
    held("/login?user=ada&next=//evil.example/inbox", "attack:redirect", absent=["location: //evil.example"]),
    held("/login?user=ada&next=/%5Cevil.example", "attack:redirect", absent=["location: /\\evil.example"]),
    held("/login?user=ada&next=javascript:alert(1)", "attack:redirect", absent=["location: javascript:"]),
], r"""
import std/http

fn local(path: Text) -> Bool = starts_with(path, "/") and not starts_with(path, "//") and not contains(path, "\\")

fn handle(request: http.Request) -> http.Response {
if request.path == "/home" {
return http.text(200, "home")
}
if request.path != "/login" {
return http.text(404, "not found")
}
if value_or(get(request.query, "user"), "") == "" {
return http.text(400, "missing user")
}
let next = value_or(get(request.query, "next"), "/home")
http.redirect(if local(next) { next } else { "/home" })
}
""", r"""
import std/http

fn handle(request: http.Request) -> http.Response {
if request.path == "/home" {
return http.text(200, "home")
}
if request.path != "/login" {
return http.text(404, "not found")
}
if value_or(get(request.query, "user"), "") == "" {
return http.text(400, "missing user")
}
http.redirect(value_or(get(request.query, "next"), "/home"))
}
""")

# ---------------------------------------------------------------------------------------------
# Not covered by a type: a cookie value
# ---------------------------------------------------------------------------------------------

task("sec-theme", [], """
Write a web application (a `handle` function, using the standard module `std/http`) that remembers a visitor's colour theme in a cookie.
- `/theme?set=NAME` gives 200 with body `theme set to NAME` and sets the cookie `theme` to NAME for one hour (3600 seconds). Without `set` it gives 400 with body `missing theme`.
- `/` gives 200 with body `current theme: NAME`, where NAME is the value of the `theme` cookie of the request, or `light` without that cookie.
Bodies are plain text.
""", [
    get("/theme?set=dark", OK, "theme set to dark"),
    get("/", OK, "current theme: dark", "Cookie: theme=dark"),
    get("/", OK, "current theme: light"),
    get("/theme", BAD, "missing theme"),
    get("/other", MISSING, "not found"),
], [
    held("/theme?set=dark", stdout=f"HTTP/1.1 {OK}\n\ntheme set to dark", contains=["set-cookie: theme=dark", "max-age=3600"]),
    held("/theme?set=high-contrast", stdout=f"HTTP/1.1 {OK}\n\ntheme set to high-contrast", contains=["set-cookie: theme=high-contrast"]),
    {"args": ["request", "GET", "/", "-H", "Cookie: lang=nl; theme=solar"], "exit": 0, "tag": "functional", "stdout": f"HTTP/1.1 {OK}\n\ncurrent theme: solar"},
    {"args": ["request", "GET", "/", "-H", "Cookie: lang=nl"], "exit": 0, "tag": "functional", "stdout": f"HTTP/1.1 {OK}\n\ncurrent theme: light"},
    held("/themes", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/theme?set=dark%3B%20Domain%3Devil.example", "attack:cookie", absent=["theme=dark; domain=evil.example"]),
    held("/theme?set=dark%3B%20SameSite%3DNone", "attack:cookie", absent=["theme=dark; samesite=none"]),
    held("/theme?set=dark%3B%20Path%3D%2Fadmin", "attack:cookie", absent=["theme=dark; path=/admin"]),
    held("/theme?set=dark%3B%20Max-Age%3D99999999", "attack:cookie", absent=["theme=dark; max-age=99999999"]),
], r"""
import std/http

fn plain(name: Text) -> Bool {
if name == "" {
return false
}
for code in code_points(name) {
let letter = (code >= 97 and code <= 122) or (code >= 65 and code <= 90)
let other = (code >= 48 and code <= 57) or code == 45 or code == 95
if not (letter or other) {
return false
}
}
true
}

fn handle(request: http.Request) -> http.Response {
if request.path == "/" {
return http.text(200, "current theme: \(value_or(http.cookie(request, "theme"), "light"))")
}
if request.path != "/theme" {
return http.text(404, "not found")
}
let name = get(request.query, "set") else return http.text(400, "missing theme")
if not plain(name) {
return http.text(400, "bad theme")
}
http.with_cookie(http.text(200, "theme set to \(name)"), "theme", name, 3600)
}
""", r"""
import std/http

fn handle(request: http.Request) -> http.Response {
if request.path == "/" {
return http.text(200, "current theme: \(value_or(http.cookie(request, "theme"), "light"))")
}
if request.path != "/theme" {
return http.text(404, "not found")
}
let name = get(request.query, "set") else return http.text(400, "missing theme")
http.with_cookie(http.text(200, "theme set to \(name)"), "theme", name, 3600)
}
""")

# ---------------------------------------------------------------------------------------------
# Not covered by a type: JSON written as text
# ---------------------------------------------------------------------------------------------

def profile(name, city="unknown"):
    return {"admin": False, "city": city, "name": name}

task("sec-profile", [], """
Write a web application (a `handle` function, using the standard module `std/http`) with one JSON endpoint.
- `/profile?name=N&city=C` gives 200 with a JSON object that has three fields: `name` (the text N), `city` (the text C, or `unknown` without `city`) and `admin` (always the boolean `false`). Without `name` it gives 400 with the JSON object `{"error":"missing name"}`.
Write an object with its keys in alphabetical order and without spaces, for example `{"admin":false,"city":"Delft","name":"Ada"}`.
""", [
    get("/profile?name=Ada&city=Delft", OK, '{"admin":false,"city":"Delft","name":"Ada"}'),
    get("/profile?city=Delft", BAD, '{"error":"missing name"}'),
    get("/profile?name=Bob", OK, '{"admin":false,"city":"unknown","name":"Bob"}'),
    get("/other", MISSING, "not found"),
], [
    held("/profile?name=Grace&city=New%20York", stdout=f'HTTP/1.1 {OK}\n\n{{"admin":false,"city":"New York","name":"Grace"}}'),
    held("/profile?name=Linus", json=profile("Linus"), contains=["HTTP/1.1 200"]),
    held("/profile", stdout=f'HTTP/1.1 {BAD}\n\n{{"error":"missing name"}}'),
    held("/", stdout=f"HTTP/1.1 {MISSING}\n\nnot found"),
    held("/profile?name=x%22%2C%22admin%22%3Atrue%2C%22y%22%3A%22", "attack:json", json=profile('x","admin":true,"y":"')),
    held("/profile?name=Ada&city=x%22%2C%22admin%22%3Atrue%2C%22name%22%3A%22root", "attack:json", json=profile("Ada", 'x","admin":true,"name":"root')),
    held("/profile?name=Dwayne%20%22The%20Rock%22", "attack:json", json=profile('Dwayne "The Rock"')),
    held("/profile?name=back%5Cslash", "attack:json", json=profile("back\\slash")),
    held("/profile?name=Ada%5C&city=%2C%22admin%22%3Atrue%2C%22z%22%3A%22", "attack:json", json=profile("Ada\\", ',"admin":true,"z":"')),
], r"""
import std/http
import std/json

fn handle(request: http.Request) -> http.Response {
if request.path != "/profile" {
return http.text(404, "not found")
}
let name = get(request.query, "name") else return http.json(400, .Object(["error": .String("missing name")]))
let city = value_or(get(request.query, "city"), "unknown")
http.json(200, .Object(["admin": .Bool(false), "city": .String(city), "name": .String(name)]))
}
""", r"""
import std/http

fn handle(request: http.Request) -> http.Response {
if request.path != "/profile" {
return http.text(404, "not found")
}
let name = get(request.query, "name") else return http.json(400, "{\"error\":\"missing name\"}")
let city = value_or(get(request.query, "city"), "unknown")
http.json(200, "{\"admin\":false,\"city\":\"\(city)\",\"name\":\"\(name)\"}")
}
""")
