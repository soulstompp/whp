<?php
// quote(): single quotes doubled, a NUL byte refused as PDO's SQLite driver refuses it.
$p = new PDO('sqlite::memory:');
foreach (["plain", "it's", "", "é", "x'y'z", "a\"b", "back\\slash"] as $q) var_dump($p->quote($q));
var_dump($p->quote('5', PDO::PARAM_INT), $p->quote('x', PDO::PARAM_LOB), $p->quote('x', PDO::PARAM_STR));
try { $p->quote("a\0b"); } catch (PDOException $e) { var_dump($e->getMessage(), $e->getCode(), $e->errorInfo); }
var_dump($p->query('select ' . $p->quote("it's") . ' as q')->fetchColumn());
