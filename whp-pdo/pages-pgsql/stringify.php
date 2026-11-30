<?php
// Who writes a number's text: the server (::text and STRINGIFY_FETCHES) or PHP (a value fetched, then printed).
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$q = "select 0.1::float8 + 0.2::float8 as a, (0.1::float8 + 0.2::float8)::text as b, 1e15::float8 + 0.3 as c, 1e300::float8 as d,"
   . " 1.0::float8 as e, 100.0::float8 as f, 2.0::float8 / 3 as g, 9223372036854775807::numeric + 1 as h,"
   . " 0.1 + 0.2 as i, 2.0 / 3 as j, 1.0 as k, 7 as l, 1.5::float4 as m, 0.1::float4 as n";
var_dump($p->query($q)->fetch(PDO::FETCH_ASSOC));
$p->setAttribute(PDO::ATTR_STRINGIFY_FETCHES, true);
var_dump($p->query($q)->fetch(PDO::FETCH_ASSOC));
