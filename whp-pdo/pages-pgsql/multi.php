<?php
// Several statements in one exec(), query() or prepare(): which run, which result the page sees.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
function ok($label, $r) { echo str_pad($label, 52), is_object($r) ? 'statement' : var_export($r, true), "\n"; }
function bad($label, Throwable $t) { echo str_pad($label, 52), get_class($t), ': ', implode(' / ', explode("\n", $t->getMessage())), "\n"; }
function rows($p) { return implode(',', $p->query('select a from m order by a')->fetchAll(PDO::FETCH_COLUMN)); }
function run($p, $sql, $values = []) { $s = $p->prepare($sql); $s->execute($values); return $s->fetchAll(PDO::FETCH_ASSOC); }
$p = new PDO($dsn);
$p->exec('create temp table m (a int)');
try { ok('exec two inserts', $p->exec('insert into m values (1); insert into m values (2), (3)')); } catch (Throwable $t) { bad('exec two inserts', $t); }
ok('rows', rows($p));
try { ok('exec insert then select', $p->exec('insert into m values (4); select * from m')); } catch (Throwable $t) { bad('exec insert then select', $t); }
try { ok('exec select then insert', $p->exec('select * from m; insert into m values (5)')); } catch (Throwable $t) { bad('exec select then insert', $t); }
try { ok('exec with an error in the middle', $p->exec('insert into m values (6); select 1/0; insert into m values (7)')); } catch (Throwable $t) { bad('exec with an error in the middle', $t); }
ok('rows', rows($p));
try { ok('exec with a trailing semicolon and blanks', $p->exec("insert into m values (8);  ;\n")); } catch (Throwable $t) { bad('exec with a trailing semicolon and blanks', $t); }
try { ok('exec begin; insert; commit', $p->exec('begin; insert into m values (9); commit')); } catch (Throwable $t) { bad('exec begin; insert; commit', $t); }
ok('in transaction after', $p->inTransaction());
try { ok('exec begin; insert (no commit)', $p->exec('begin; insert into m values (10)')); } catch (Throwable $t) { bad('exec begin; insert (no commit)', $t); }
ok('in transaction after', $p->inTransaction());
try { ok('rollBack', $p->rollBack()); } catch (Throwable $t) { bad('rollBack', $t); }
ok('rows', rows($p));
try { ok('exec update; delete; select', $p->exec('update m set a = a + 100 where a > 8; delete from m where a = 1; select 1')); } catch (Throwable $t) { bad('exec update; delete; select', $t); }
try { ok('exec select; update', $p->exec('select 1; update m set a = a')); } catch (Throwable $t) { bad('exec select; update', $t); }
try { ok('exec a syntax error on the second', $p->exec("select 1;\nselec 2")); } catch (Throwable $t) { bad('exec a syntax error on the second', $t); }
try { ok('prepare select 1; select 2', run($p, 'select 1 as a; select 2 as b')); } catch (Throwable $t) { bad('prepare select 1; select 2', $t); }
try { ok('prepare insert; select', run($p, 'insert into m values (11); select count(*) as n from m')); } catch (Throwable $t) { bad('prepare insert; select', $t); }
ok('rows', rows($p));
try { ok('prepare two statements with a value', run($p, 'insert into m values (?); select ?::int as v', [13, 14])); } catch (Throwable $t) { bad('prepare two statements with a value', $t); }
ok('rows', rows($p));
try { ok('query one statement and a comment after ;', $p->query('select 1 as a; -- trailing')->fetchAll(PDO::FETCH_ASSOC)); } catch (Throwable $t) { bad('query one statement and a comment after ;', $t); }
try { ok('query one statement and ; at the end', $p->query('select 1 as a;')->fetchAll(PDO::FETCH_ASSOC)); } catch (Throwable $t) { bad('query one statement and ; at the end', $t); }
try { $s = $p->query('select 1 as a;'); ok('nextRowset', $s->nextRowset()); } catch (Throwable $t) { bad('nextRowset', $t); }
