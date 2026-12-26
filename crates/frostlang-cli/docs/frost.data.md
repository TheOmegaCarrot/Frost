# The documentation as Frost data

The documentation of the language, of every module `frost` installs, and of the `frost` command is also available as Frost data. This is one Map that a script can search, filter, and turn into other forms.
This page describes that Map.

[`frost docs --format frost -o docs.frst`](frost:host.frost#docs) writes the file `docs.frst`, a module whose export `docs` holds the Map.
The examples on this page that read the data assume `def docs = import('docs').docs`, in a script beside that file.
The shape of the data may change from one version of Frost to the next.

## The docs Map

`docs` is a Map with three keys:

- `documents`: every document, such as the globals, a module, or a page, with its content.
- `index`: one record for each document, entry, and type.
- `references`: for each place that links point to, the places whose documentation holds those links.

A value that comes in several kinds, such as a block, is a Map with a `kind` key, a String naming the kind.
Its other keys depend on the kind.

Every Map has all the keys this page lists for it.
A key whose value is absent holds `null`.
The one exception is an example's [expectation](frost:host.frost.data#examples-and-code).

## Documents

Each element of `documents` is a Map with two keys: `document`, the document's id, and `content`, what it says.

The documents come in reading order:

1. The globals.
2. The introduction's pages, then the language reference's pages, then the `frost` command's own pages.
3. Each module, in order of import path, each followed by the documents of its namespaces.

### Document ids

A document's id is a Map tagged by `kind`:

| `kind` | Other keys | Example |
|---|---|---|
| `'globals'` | none | `{kind: 'globals'}` |
| `'module'` | `path`, the module's import path | `{kind: 'module', path: 'std.math'}` |
| `'namespace'` | `module`, the module's import path, and `namespace`, the namespace's name within it | `{kind: 'namespace', module: 'ext.formats', namespace: 'json'}` |
| `'page'` | `family` and `name` | `{kind: 'page', family: 'lang', name: 'types.numbers'}` |

A namespace's document is the part of a module's documentation about one Map of functions that the module holds, as `json` of [`ext.formats`].
Only some of a module's Maps have a document of their own.
The others, such as `nums` in `std.math`, are entries in the module's document.
So an entry whose `item_kind` is `'namespace'` documents a Map without a document of its own.

A page's `family` is `'intro'` for the introduction, `'lang'` for the language reference, or `'host'` for the `frost` command's own pages.
A page's path is its family, a `.`, and its name, as `'lang.types.numbers'`.
Links name a page by its path, and the globals' document as `'lang.globals'`.
A page whose name holds a `.` is under the page named by what comes before the last `.`, as `types.numbers` is under `types`.

To find a document by its id:

```frost illustrative
def math = docs.documents @ find($($.document == {kind: 'module', path: 'std.math'}))

math.content.title   # 'std.math'
```

### Document content

A document's `content` is a Map:

- `name`: a short name for the document:
  - for the globals, `'globals'`.
  - for a module, its name without the `std.` or `ext.` prefix, as `'math'`.
  - for a namespace, its name preceded by its module's, as `'formats.json'`.
  - for a page, the page's name, as `'types.numbers'`.
- `title`: the title, a String.
- `summary`: what the document is about, in brief, as [inline text](frost:host.frost.data#inline-text).
- `body`: everything after the summary, as an Array of [blocks](frost:host.frost.data#blocks), in the order written.

## Blocks

A block is one part of a document's body, such as a paragraph, a section, or the entry for a function.
Each block is a Map tagged by `kind`:

| `kind` | Other keys |
|---|---|
| `'paragraph'` | `text` |
| `'section'` | `title`, `name`, `content` |
| `'entry'` | `path`, `item_kind`, `summary`, `body` |
| `'type'` | `name`, `summary`, `body` |
| `'signature'` | `path`, `forms` |
| `'example'` | `code`, `expect` |
| `'code'` | `language`, `code` |
| `'list'` | `ordered`, `items` |
| `'table'` | `alignments`, `header`, `rows` |

Blocks nest.
A section holds the blocks under its heading.
An entry or a type holds its body.
A list holds blocks in each item.

This function gives every block of an Array, and every block within them, in the order written:

```frost illustrative
defn all_blocks(blocks) -> blocks @ flat_map(fn block -> [block] + match block {
    {kind: 'section', content} => all_blocks(content),
    {kind: 'entry' | 'type', body} => all_blocks(body),
    {kind: 'list', items} => items @ flat_map(all_blocks),
    _ => [],
})
```

### Paragraphs and sections

A paragraph's `text` is its [inline text](frost:host.frost.data#inline-text).

A section is a heading and the blocks under it.
Its `title` is the heading's inline text.
Its `content` is the blocks under it, which may include sections of their own.
Its `name` is what a link names the section by.
The name is the title's ASCII letters and digits, lowercased, with each run of other characters between them written as one `-`.
For the title `Rest parameters`, the name is `'rest-parameters'`.
The name is `null` for a title with no ASCII letter or digit.

### Entries and types

An entry documents one global, or one item of a module, such as a function or a constant.
Its `path` is the item's path within its module, as `'round'` in `std.math`, or `'json.encode'` in `ext.formats`.
The path is the same in the document of the namespace `json`.
Its `item_kind` is the kind of item it documents:
`'function'`, `'namespace'` for a Map whose keys are items in turn, or `'constant'` for any other value, an Opaque included.
Its `summary` is inline text saying briefly what the item is or does.
Its `body` is the blocks documenting it further.
Entries may sit inside sections: the globals' entries are grouped into sections by topic.

```frost illustrative
def globals = docs.documents @ find($($.document == {kind: 'globals'}))
def map_entry = all_blocks(globals.content.body) @ find($($.kind == 'entry' and $.path == 'map'))

map_entry.summary
# [{kind: 'text', text: 'Calls a function on each element of an Array, or each entry of a Map, and returns the results.'}]
```

A type documents a kind of value that functions return, such as an Opaque, or a Map of functions.
Its `name` is the type's name.
Its `summary` and `body` are the same as in an entry.
If the type is a Map of functions, the type's `body` holds an entry for each function, a member of the type.
A member's path begins with the type's name and a `.`, as `'cell.get'` in the type `cell`.

A page's body holds no entries or types.

### Signatures

A signature gives the ways a function is called.
An entry whose `item_kind` is `'function'`, as every type's member is, begins with a signature, the first block of its `body`.
Any other entry has none.

A signature's `path` is the function as the document's examples call it:

- In a module's own document, the document's `name`, a `.`, and the entry's path, as `'math.round'`.
- In a namespace's document, the namespace's own name and the path within it, as `'json.encode'`.
- Elsewhere, the entry's path: `'map'` for a global, and `'cell.get'` for a type's member.

`forms` is an Array of Maps, one for each way of calling the function:

- `parameters`: an Array holding a name for each argument, in order.
- `rest`: the name standing for any number of further arguments. It is `null` if there is none.

[`global@reduce`], called with two or three arguments, has two forms:

```frost illustrative
[
    {parameters: ['collection', 'function'], rest: null},
    {parameters: ['collection', 'initial', 'function'], rest: null},
]
```

### Examples and code

An example is Frost code.
Its `code` is a String.
Its `expect` says what running the code gives.
It is `null` for code shown without its outcome, such as code that needs a file or the host.

`expect` may lack keys: it holds only the keys that apply.

- `result`: the value the code gives.
- `raises`: an Array of Strings, for code that raises an error. The error's message contains each String, ignoring case.
- `printed`: an Array holding the text of each [`global@print`], in order. It is present only where the documentation says what the code prints.

Every `expect` has `result` or `raises`, and never both.
A `result` of `null` means the code gives `null`.

A `'code'` block is code that is not an example to run, such as a shell command, a program's output, or Frost code shown because it is rejected.
Its `code` is the code, a String.
Its `language` is a String naming the code's language, as `'sh'`, `'text'`, or `'rejected-frost'`, or `null`.

### Lists and tables

A list's `ordered` is `true` for a numbered list, and `false` for a bulleted one.
`items` is an Array with one element for each item, each an Array of blocks.

A table's `header` is an Array of the header row's cells.
Its `rows` is an Array of the other rows, each an Array of its cells.
Every cell is inline text.
`alignments` is an Array with one String for each column.
The String says how the column is aligned: `'left'`, `'center'`, `'right'`, or `'none'`.

## Inline text

Inline text, such as a paragraph's text or a summary, is an Array of elements, each a Map tagged by `kind`:

| `kind` | Other keys |
|---|---|
| `'text'` | `text`, a String |
| `'code'` | `code`, a String |
| `'emphasis'` | `text`, inline text |
| `'strong'` | `text`, inline text |
| `'link'` | `target`, what the link points to; `text`, inline text |

No text or code in inline text holds a line break.

This function gives the plain text of inline text:

```frost
defn plain_text(inline) -> inline
    @ map(fn element -> match element {
        {kind: 'text', text} => text,
        {kind: 'code', code} => code,
        {kind: 'emphasis' | 'strong' | 'link', text} => plain_text(text),
    })
    @ join('')

plain_text([
    {kind: 'text', text: 'Returns '},
    {kind: 'code', code: 'null'},
    {kind: 'text', text: ' for an '},
    {kind: 'emphasis', text: [{kind: 'text', text: 'empty'}]},
    {kind: 'text', text: ' file.'},
])
#= {result: 'Returns null for an empty file.'}
```

### Links

A link's `target` is a Map tagged by `kind`:

- `'frost'`: a link to something documented, such as a page, a module, a global, or an entry.
  `path` is the path as the link writes it, perhaps relative to the document, as `'seed'` within `std.random`.
  `disambiguator` says what kind of thing the path names, where the path alone could name more than one.
  It is `'type'`, `'item'` (anything but a type), or `'global'`.
  It is `null` where the link does not say.
  `path` never includes it.
  `target` is the [target](frost:host.frost.data#targets) the link points to.
- `'frost_section'`: a link to a section of a document.
  `path` is the document's path as the link writes it.
  `section` is the section's name.
  `target` is the section's target.
- `'url'`: a link to anything else.
  `url` is a String.

In a `'frost'` or `'frost_section'` link, `target` is `null` only where the link points into a standard library module that the documentation leaves out.
A program may leave out the documentation of a module it does not provide.
Show such a link as its text alone.

## Targets

A target names a place in the documentation.
It is a Map tagged by `kind`.
Every target has `document`: the id of the document itself, or of the document holding the entry, type, or section.

| `kind` | Other keys | Example |
|---|---|---|
| `'document'` | none | `{kind: 'document', document: {kind: 'module', path: 'std.math'}}` |
| `'entry'` | `path`, the entry's path | `{kind: 'entry', document: {kind: 'globals'}, path: 'map'}` |
| `'type'` | `name`, the type's name | `{kind: 'type', document: {kind: 'module', path: 'std.random'}, name: 'rng'}` |
| `'section'` | `name`, the section's name | `{kind: 'section', document: {kind: 'page', family: 'lang', name: 'functions'}, name: 'rest-parameters'}` |

## The index

`index` is an Array with a record of each document, entry, and type.
It lists each document in the order of `documents`, followed by the document's entries and types in the order written.

A record is a Map:

- `target`: the [target](frost:host.frost.data#targets) of what it records: a document, an entry, or a type.
- `item_kind`: for an entry, its [`item_kind`](frost:host.frost.data#entries-and-types); `null` for a document and for a type.

The functions of [`std.math`], by their paths:

```frost illustrative
def math = {kind: 'module', path: 'std.math'}

docs.index
    @ filter($($.target.document == math and $.item_kind == 'function'))
    @ map($($.target.path))
# ['round', 'floor', 'ceil', ...]
```

## References

`references` is an Array with an element for each target that links point to.
Each element is a Map with two keys:

- `target`: the target.
- `referenced_by`: an Array of the targets whose documentation holds a link to it.

A link's referrer is the innermost entry or type holding it.
For a link in no entry or type, the referrer is its document.
Each referrer appears once, however many of its links point to the target.
A target nothing links to has no element.
The order of `references` and of `referenced_by` is unspecified.

What links to [`global@map`]:

```frost illustrative
def map_target = {kind: 'entry', document: {kind: 'globals'}, path: 'map'}

docs.references @ find($($.target == map_target)) @ dig('referenced_by')
# [{kind: 'document', document: {kind: 'page', family: 'intro', name: 'errors'}}, ...]
```
