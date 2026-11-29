# Http

The `ext.http` module makes HTTP and HTTPS requests: calling web APIs, sending data, and downloading files.
It is an extension, which a host installs; the `frost` command installs every first-party extension.
A host may limit how large a response may be; a larger one fails with the kind `'too_large'`.

```frost illustrative
def http = import('ext.http')
```

Requests go through a client, which [`client`] makes.
Each request returns a result Map, which says whether a response arrived and holds the response or what went wrong:

```frost illustrative
def api = http.client({base_url: 'https://api.example.com/v1'})
def result = api.get('users', {query: {page: 2}})

if result.ok: result.response.body
else: result.error.message
```

Sending a request raises an error only if its arguments are invalid, such as a malformed URL; nothing is sent then.
Any failure after sending, such as a refused connection or a timeout, is part of the result.

Durations, such as timeouts, are Int microseconds; [`std.time.seconds`] and its kin make them.
To send or read JSON, encode the request body and decode the response body with [`ext.formats.json`].

The other functions build what a request needs without sending anything:
URLs ([`parse_url`], [`build_url`]), form bodies ([`form`]), and authorization headers ([`auth.bearer`], [`auth.basic`]).

## `client`

Makes a client, which sends requests.

```frost illustrative
http.client()
http.client(config)
```

A client applies its `config` to every request and keeps connections open for reuse,
so send all the requests to a server through one client.

`config` is a Map, and every key is optional:

| Key | Value | Default |
|---|---|---|
| `base_url` | A String: an http or https URL that relative request URLs join onto | (none) |
| `headers` | A Map of headers every request sends, written as a request's `headers` ([`http_client.request`]) | (none) |
| `timeout` | Int microseconds: the longest a whole request may take, its response's body included | (none) |
| `connect_timeout` | Int microseconds: the longest making a connection may take | 10 seconds |
| `read_timeout` | Int microseconds: the longest wait for the response to begin, or for more of its body | 30 seconds |
| `redirects` | An Int: the most redirects a request follows | 10 |
| `decompress` | A Bool: whether compressed responses are decompressed | `true` |
| `verify_tls` | A Bool: whether HTTPS servers' certificates are verified | `true` |
| `ca` | An Array of extra certificate authorities to trust, each the content of a PEM file, as a String or Bytes | (none) |
| `system_ca` | A Bool: whether the operating system's trusted authorities are trusted | `true` |
| `proxy` | A String, the URL of a proxy to send every request through, or `false` for none | The environment's proxies |

A relative URL joins `base_url` as a path joins a directory:
the base with a trailing `/`, then the relative URL without any leading `/`.
So `'users'` and `'/users'` both join `'https://api.example.com/v1'` as `'https://api.example.com/v1/users'`.
A URL with a scheme, such as `'https://other.example/'`, ignores `base_url`.

A client's `headers` are sent with every request.
A request's own header replaces a client header of the same name (names compare without regard to case).
Unless `headers` names one, a client sends a `user-agent` header naming the extension and its version;
to send no `user-agent`, give it an empty Array: `{['user-agent']: []}`.

The wait for a response to begin includes the time spent sending the request's body.
So a long upload needs a longer `read_timeout`; since it is set per client, give uploads a client of their own.

With `redirects` set to `0`, a client follows no redirects: a redirect response, such as a `302`, is the result.

With `decompress` set to `false`, the client asks for no compression.
A body then comes exactly as the server sent it, headers included, even if the server compressed it anyway.

Each element of `ca` may hold several certificates, which are trusted along with the operating system's authorities.
With `system_ca` set to `false`, only the `ca` certificates are trusted; with no `ca` either, every HTTPS request fails.
With `verify_tls` set to `false`, any server certificate is accepted, whatever `ca` and `system_ca` say.

`proxy` is an http or https URL, taken as http if it has no scheme.
By default, a client uses the proxies named by environment variables such as `http_proxy`;
on macOS and Windows, the system's proxy settings fill in for any the environment does not name.
The variable `no_proxy` lists hosts that these proxies are not used for; requests to the local machine go through them unless `no_proxy` names it.

`client` raises an error if:

- `config` has a key not listed above, a value of the wrong type, or a negative timeout or `redirects`;
- `base_url` is not an http or https URL, or has a query or a fragment;
- `headers` is invalid, by the rules for a request's `headers` ([`http_client.request`]);
- an element of `ca` holds no certificate;
- `proxy` is not an http or https URL.

```frost
http.client({base_url: 'https://api.example.com/v1?key=1'})
#= {raises: 'base_url'}
```

## `http_client` {.type}

The Map of functions that [`client`] returns, which send requests with the client's settings and connections.

A client's functions are listed below as `http_client.get` and so on; call them on the client you made, as `api.get('users')`.
[`http_client.request`] sends any request, [`http_client.get`] and its kin send a request with one method, and [`http_client.request_all`] sends several at once.

Every request returns a result Map.
A request that got a response, whatever its status code, returns `{ok: true, response: response}`.
So `ok` means a response arrived: a `404` response is `ok` too, and `response.code` says whether the server succeeded.
The response is a Map:

| Key | Value |
|---|---|
| `code` | The status code, an Int |
| `headers` | A Map from each header's name, in lowercase, to its value, or to an Array of its values if the header is repeated |
| `body` | The body |
| `file` | For a request with `save_to`, the absolute path of the saved file, present in place of `body` |
| `url` | The final URL, after any redirects |

A body or a header's value is a String if it is valid UTF-8, and otherwise Bytes, regardless of its `content-type`.
Unless the client's `decompress` is `false`, a compressed body is decompressed, and the headers describe the body as decompressed.

```frost illustrative
def result = api.get('users/7')

result.ok and result.response.code == 200   # true
result.response.headers['content-type']     # 'application/json'
```

A request that failed returns `{ok: false, error: {kind: kind, message: message}}`.
`message` describes the failure for a person to read; `kind` is one of:

| Kind | The request failed because |
|---|---|
| `'timeout'` | a timeout passed |
| `'connect'` | no connection could be made, as when the host is unknown, refuses the connection, or fails TLS verification |
| `'redirect'` | there were more redirects than the client follows, or a redirect loop |
| `'body'` | the request's body could not be sent, as when its `body_file` could not be read; or the response's body could not be read in full, as when the connection closed partway |
| `'decode'` | the response's body could not be decompressed |
| `'save'` | the response's body could not be saved to its `save_to` file |
| `'too_large'` | the response's body was larger than the host allows |
| `'request'` | any other failure; `message` gives the details |

```frost illustrative
def result = http.client().get('https://unknown-host.invalid/')
result.ok           # false
result.error.kind   # 'connect'
```

### `http_client.request`

Sends a request that a Map describes.

```frost illustrative
http_client.request(config)
```

`config` is a Map; only `url` is required:

| Key | Value | Default |
|---|---|---|
| `url` | The URL, as a String or as a URL Map ([`parse_url`]) | Required |
| `method` | The method, a String | `'GET'` |
| `query` | A Map of parameters to add to the URL's query, each a String, Int, Bool, `null`, or an Array of these | (none) |
| `headers` | A Map of headers to send, each a String or an Array of Strings | (none) |
| `body` | The body to send, a String or Bytes | (none) |
| `body_file` | The path of a file to send as the body, in place of `body` | (none) |
| `timeout` | Int microseconds: the longest the whole request may take, replacing the client's `timeout` | The client's |
| `save_to` | The path of a file to save the response's body to | (none) |

A relative `url` joins the client's `base_url` ([`client`]).
A user and password in the URL are sent as Basic authorization, unless the request's or the client's `headers` give an `authorization` header.
The URL's fragment is never sent.

The standard methods, `GET`, `HEAD`, `POST`, `PUT`, `DELETE`, `PATCH`, `OPTIONS`, `TRACE`, and `CONNECT`,
may be written in any case and are sent in uppercase; any other method is sent exactly as written.

The parameters in `query` are added after any query the URL already has, sorted by name, as a Map's keys are ([`lang.types.collections`]).
`null` adds a parameter without a value, and an Array repeats the parameter once for each element:

```frost illustrative
api.get('search?lang=en', {query: {q: 'frost lang', page: 2, tag: ['a', 'b'], all: null}})
# requests https://api.example.com/v1/search?lang=en&all&page=2&q=frost+lang&tag=a&tag=b
```

A header with an Array of values is repeated once for each element.
A name may be in any case, but two names in one Map may not differ only in case.
To leave out a header the client sends, give it an empty Array, as `{['user-agent']: []}`.
The client sets `host`, `content-length`, `transfer-encoding`, and `accept-encoding` itself;
naming one in a request's or a client's `headers` raises an error.

A `body` is sent with any method.
To send a file instead, give `body_file`, the path of a regular file.

With `save_to`, the response's body is saved to a file, and the response holds `file`, the file's absolute path, in place of `body`.
The file's directory must already exist.
The body is first written to a temporary file next to the `save_to` path, and moved into place only once it is complete,
so a failed request leaves any existing file unchanged.
A saved body has no size limit, whatever the host's limit on responses.
The body is saved whatever the status code, so an error page would replace the file.
To avoid that, save to a new path, and move the file into place ([`std.fs.move`]) after checking `code`.

```frost illustrative
def result = http.client().get('https://example.com/data.csv', {save_to: 'data.csv'})
result.response.file   # the absolute path of data.csv
```

A `body_file` is read as it is sent, up to the length it has when the request starts;
if it is cut short meanwhile, the request fails.
A redirect that would send the body again is not followed for a `body_file`: the redirect response is the result.
(A redirect that turns the request into a `GET`, such as a `303`, is followed.)

`request` raises an error if:

- `config` has no `url`, has a key not listed above, has a value of the wrong type, or has a negative `timeout`;
- the URL is relative and the client has no `base_url`, or the URL is not an http or https URL;
- the method, or a header's name or value, is invalid;
- `config` has both `body` and `body_file`;
- `body_file` is not a regular file the host can read;
- `save_to` names a directory, or a file in a directory that does not exist.

```frost
http.client().request({url: '/users'})
#= {raises: 'base_url'}
```

```frost
http.client().request({url: 'https://example.com/', headers: {host: 'example.org'}})
#= {raises: 'host'}
```

### `http_client.get`

Sends a `GET` request.

```frost illustrative
http_client.get(url)
http_client.get(url, options)
```

`url` is the request's URL, a String or a URL Map, and `options` is a Map holding any of the other keys [`http_client.request`] takes, except `method`.
`get` returns a result Map ([`http_client`]).
It raises an error if `options` holds `url` or `method`, and for the same reasons as [`http_client.request`].

```frost illustrative
def time = import('std.time')

def api = http.client({base_url: 'https://api.example.com/v1'})
def result = api.get('users', {query: {page: 2}, timeout: time.seconds(5)})
```

### `http_client.head`

Sends a `HEAD` request, whose response has headers but an empty body.

```frost illustrative
http_client.head(url)
http_client.head(url, options)
```

Same arguments and result as [`http_client.get`].

### `http_client.delete`

Sends a `DELETE` request.

```frost illustrative
http_client.delete(url)
http_client.delete(url, options)
```

Same arguments and result as [`http_client.get`].

### `http_client.post`

Sends a `POST` request.

```frost illustrative
http_client.post(url)
http_client.post(url, options)
```

Same arguments and result as [`http_client.get`].
The body goes in `options`, as `body` or `body_file`; with neither, the request has no body:

```frost illustrative
def json = import('ext.formats.json')

api.post('users', {
    headers: {['content-type']: 'application/json'},
    body: json.encode({name: 'Ada'}),
})
```

### `http_client.put`

Sends a `PUT` request.

```frost illustrative
http_client.put(url)
http_client.put(url, options)
```

Same arguments and result as [`http_client.get`], with the body as for [`http_client.post`].

### `http_client.patch`

Sends a `PATCH` request.

```frost illustrative
http_client.patch(url)
http_client.patch(url, options)
```

Same arguments and result as [`http_client.get`], with the body as for [`http_client.post`].

### `http_client.request_all`

Sends several requests at once, and returns their results in the same order.

```frost illustrative
http_client.request_all(configs)
http_client.request_all(configs, options)
```

`configs` is an Array of Maps, each as [`http_client.request`] takes.
`request_all` returns an Array of result Maps ([`http_client`]), in the order of `configs`.
`options` may hold `concurrency`, the number of requests sent at the same time: `8` by default, and `1` sends them one at a time.

```frost illustrative
def pages = range(1, 6) @ map(fn page -> {url: 'users', query: {page: page}})
def results = api.request_all(pages, {concurrency: 2})
```

Every config is checked before any request is sent: if any one is invalid, `request_all` raises an error and sends nothing.
It also raises an error if `options` has another key, or if `concurrency` is less than `1`.

```frost
http.client().request_all([{url: 'https://example.com/'}, {url: 'users'}])
#= {raises: 'base_url'}
```

## `parse_url`

Parses an http or https URL into a URL Map.

```frost illustrative
http.parse_url(url)
```

`url` is a String.
`parse_url` returns `null` for text that is not an http or https URL, such as a relative URL or one with another scheme.
A request takes a URL Map as its `url`, and [`build_url`] turns one back into text.

A URL Map always has `host`, `path`, and `tls`, and has each other key only if the URL has that part:

| Key | Value |
|---|---|
| `host` | The host name or IP address, an IPv6 address in brackets |
| `path` | The path, at least `'/'` |
| `tls` | `true` for https, `false` for http |
| `port` | The port, an Int, unless it is the scheme's default |
| `query` | The query, without its `?` |
| `user` | The user name |
| `password` | The password |
| `fragment` | The fragment, without its `#` |

Every part but `host` stays percent-encoded, as it appears in the URL's text: `'a%20b'` stays `'a%20b'`.

```frost
http.parse_url('https://api.example.com:8443/v1/users?page=2#top')
#= {result: {host: 'api.example.com', path: '/v1/users', tls: true, port: 8443, query: 'page=2', fragment: 'top'}}
```

The URL is normalized: the host is lowercased, with an international domain name in its ASCII (`xn--`) form; the scheme's default port is dropped; and the path is at least `/`:

```frost
http.parse_url('HTTP://Example.com:80')
#= {result: {host: 'example.com', path: '/', tls: false}}
```

Normalizing also resolves `.` and `..` in the path, and percent-encodes a character that a part may not hold, such as a space:

```frost
http.parse_url('http://example.com/docs/../a b')
#= {result: {host: 'example.com', path: '/a%20b', tls: false}}
```

```frost
http.parse_url('example.com/users')
#= {result: null}
```

## `build_url`

Builds the text of a URL from a URL Map.

```frost illustrative
http.build_url(parts)
```

`parts` is a URL Map, as [`parse_url`] describes.
`host`, `path`, and `tls` are required.
Any other part is optional; to leave one out, omit its key.

Characters that a part may not hold are percent-encoded, and existing percent-escapes are kept.
The URL is normalized as [`parse_url`] describes, and the path gains a leading `/` if it lacks one.

```frost
http.build_url({host: 'localhost', port: 8080, path: 'health check', tls: false})
#= {result: 'http://localhost:8080/health%20check'}
```

Building the URL Map that [`parse_url`] returns gives back the URL, in its normalized form:

```frost
http.build_url(http.parse_url('https://ada:pw@example.com:8443/a%20b?q=1#top'))
#= {result: 'https://ada:pw@example.com:8443/a%20b?q=1#top'}
```

`build_url` raises an error if `parts` lacks a required key, has another key, or has a value of the wrong type,
if `port` is not from 0 to 65535, or if `host` is not a valid host.
A `host` holding a port raises an error; the port goes in `port`:

```frost
http.build_url({host: 'localhost:8080', path: '/', tls: false})
#= {raises: 'invalid host'}
```

## `form`

Encodes a Map as a URL-encoded form body.

```frost illustrative
http.form(fields)
```

`fields` is a Map from each field's name, a String, to its value:
a String, an Int, a Bool, `null` for a field without a value, or an Array of these to repeat the field once for each element.
`form` raises an error for a name or value of any other type.
The fields are sorted by name, as a Map's keys are ([`lang.types.collections`]).

```frost
http.form({name: 'Ada Lovelace', langs: ['en', 'fr'], member: true})
#= {result: 'langs=en&langs=fr&member=true&name=Ada+Lovelace'}
```

To send a form, give it as a request's `body`, with a `content-type` header of `application/x-www-form-urlencoded`:

```frost illustrative
api.post('signup', {
    headers: {['content-type']: 'application/x-www-form-urlencoded'},
    body: http.form({name: 'Ada Lovelace', langs: ['en', 'fr']}),
})
```

## `auth.bearer`

Returns an `authorization` header carrying a bearer token.

```frost illustrative
http.auth.bearer(token)
```

`token` is a String.
The result is a Map with one entry, `authorization`, to give as a request's or a client's `headers`,
or to join with other headers by `+`:

```frost
http.auth.bearer('abc123') + {accept: 'application/json'}
#= {result: {authorization: 'Bearer abc123', accept: 'application/json'}}
```

## `auth.basic`

Returns an `authorization` header carrying a user and password, for Basic authentication.

```frost illustrative
http.auth.basic(user, password)
```

The result is a Map with one entry, as [`auth.bearer`] returns.
Both Strings are sent as UTF-8.
Basic authentication separates the user from the password with a `:`,
so `basic` raises an error if `user` contains one; the password may contain any character.

```frost
http.auth.basic('Aladdin', 'open sesame')
#= {result: {authorization: 'Basic QWxhZGRpbjpvcGVuIHNlc2FtZQ=='}}
```
