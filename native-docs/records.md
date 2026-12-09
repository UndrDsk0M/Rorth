# Update a record

Rorth accepts flat JSON objects with string keys and integer or string values. This program adds a status to a ticket record while keeping its original name.

```forth
: label dup "count" get 4 >= if "group" else "standard" then ;
: classify label "status" swap put ;
{"name":"İpek","count":4} classify
dup "name" get .
"status" get .
```

**Output**

```text
İpek
group
```

Inside `label`, `dup` keeps one copy of the record while `get` reads the ticket count from the other. The word leaves two items, the record and its label. In `classify`, pushing the key and using `swap` puts the items in the order that `put` expects: record, key, value. The result is an updated record. To print a field, read it with `get` and then use `.`.

## Keep the original

```forth
{"count":3} dup "count" 4 put
"count" get .
"count" get .
```

**Output**

```text
4
3
```

The first lookup uses the updated record. The second uses the original that `dup` kept beneath it.
