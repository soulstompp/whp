<?php
// quote(): single quotes doubled, and a NUL byte as PDO's PostgreSQL driver takes it.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
foreach (["plain", "it's", "", "é", "x'y'z", "a\"b", "back\\slash"] as $q) var_dump($p->quote($q));
var_dump($p->quote('5', PDO::PARAM_INT), $p->quote('x', PDO::PARAM_LOB), $p->quote('x', PDO::PARAM_STR));
try { var_dump($p->quote("a\0b")); } catch (PDOException $e) { var_dump($e->getMessage(), $e->getCode(), $e->errorInfo); }
var_dump($p->query('select ' . $p->quote("it's") . ' as q')->fetchColumn());
