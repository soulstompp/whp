<?php
// Who writes a float's text: SQLite (|| and STRINGIFY_FETCHES) or PHP (a float fetched, then printed).
$p = new PDO('sqlite::memory:');
$q = "select 0.1 + 0.2 as a, (0.1 + 0.2) || '' as b, 1e15 + 0.3 as c, 1e300 as d, 1.0 as e, 100.0 as f, 2.0/3 as g, 9223372036854775807 + 1 as h";
var_dump($p->query($q)->fetch(PDO::FETCH_ASSOC));
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
var_dump($p->query($q)->fetch(PDO::FETCH_ASSOC));
