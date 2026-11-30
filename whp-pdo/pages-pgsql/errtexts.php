<?php
// The driver's error texts: each error's message, getCode() and errorInfo (state, driver code, and
// libpq's text with its LINE, caret, DETAIL, HINT and CONTEXT lines), a lock timeout, RAISE from a
// DO block with its own SQLSTATE, and notices.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
$p->exec('drop schema if exists perr cascade');
$p->exec('create schema perr');
$p->exec('create table perr.parent (id int primary key)');
$p->exec("create table perr.t (id int primary key, n int not null, c int check (c > 0) constraint c_small check (c < 100), f int references perr.parent (id), e text unique)");
$p->exec("insert into perr.t values (1, 1, 1, null, 'x')");
function err($p, $label, $sql, $how = 'exec') {
    echo "== $label\n";
    try {
        if ($how === 'exec') { var_dump($p->exec($sql)); }
        elseif ($how === 'query') { $s = $p->prepare($sql); $s->execute(); var_dump($s->fetchAll(PDO::FETCH_NUM)); }
        else { $s = $p->prepare($sql); $s->execute($how); var_dump($s->fetchAll(PDO::FETCH_NUM)); }
    } catch (PDOException $e) {
        echo 'message: ', var_export($e->getMessage(), true), "\n";
        echo 'code:    ', var_export($e->getCode(), true), "\n";
        echo 'info:    ', var_export($e->errorInfo, true), "\n";
    }
}
err($p, 'undefined table', 'select * from nope', 'query');
err($p, 'undefined column', 'select nope from perr.t', 'query');
err($p, 'undefined column, a hint', 'select perr.t.idd from perr.t', 'query');
err($p, 'undefined function, a hint', "select nope_fn(1)", 'query');
err($p, 'syntax error', 'selec 1');
err($p, 'syntax error at end', 'select (1');
err($p, 'syntax error on line 3', "select 1,\n  2,\n  3 4");
err($p, 'syntax error after a tab and a multibyte letter', "select 'é',\t'á' 'b' x y");
err($p, 'syntax error far into a long line', 'select ' . str_repeat('1 + ', 40) . '1 1 + ' . str_repeat('2 + ', 40) . '2');
err($p, 'unique violation (primary key)', "insert into perr.t values (1, 1, 1, null, 'y')");
err($p, 'unique violation (unique column)', "insert into perr.t values (2, 1, 1, null, 'x')");
err($p, 'not-null violation', "insert into perr.t values (3, null, 1, null, 'z')");
err($p, 'check violation', "insert into perr.t values (4, 1, 0, null, 'w')");
err($p, 'named check violation', "insert into perr.t values (5, 1, 100, null, 'v')");
err($p, 'foreign key violation', "insert into perr.t values (6, 1, 1, 9, 'u')");
err($p, 'division by zero', 'select 1 / 0', 'query');
err($p, 'division by zero, prepared', 'select 1 / ?::int', ['0']);
err($p, 'bad cast', "select 'abc'::int", 'query');
err($p, 'bad cast of a bound value', 'select ?::int', ['abc']);
err($p, 'bad cast of a bound value to a date', 'select ?::date', ['2026-13-45']);
err($p, 'numeric out of range', 'select 2147483647::int + 1', 'query');
err($p, 'value too long', "select 'abcd'::varchar(3)::text, cast('abcd' as varchar(3))", 'query');
err($p, 'string too long into a column', "create temp table vc (a varchar(2)); insert into vc values ('abc')");
err($p, 'RAISE EXCEPTION with a custom SQLSTATE', "do \$\$ begin raise exception 'custom % text', 42 using errcode = 'WH001', detail = 'the detail', hint = 'the hint'; end \$\$");
err($p, 'RAISE EXCEPTION, default SQLSTATE', "do \$\$ begin raise exception 'plain'; end \$\$");
err($p, 'RAISE with a known SQLSTATE name', "do \$\$ begin raise exception using errcode = 'unique_violation', message = 'made up'; end \$\$");
err($p, 'an error inside a function, with its CONTEXT', "do \$\$ declare x int; begin x := 1 / 0; end \$\$");
err($p, 'a multi-line message', "do \$\$ begin raise exception E'line one\\nline two'; end \$\$");
err($p, 'an unknown error class', "do \$\$ begin raise exception 'odd' using errcode = '99999'; end \$\$");
err($p, 'a permission error', "set session_authorization = 'nosuchrole'");
err($p, 'an invalid parameter value', "set lock_timeout = 'soon'");
err($p, 'an unknown setting', "set nosuch.thing.at.all = 1; show nosuch_setting");
echo "#### inside an aborted transaction\n";
$p->beginTransaction();
err($p, 'the failing statement', 'select 1 / 0', 'query');
var_dump($p->inTransaction());
err($p, 'the next statement', 'select 1', 'query');
err($p, 'the next statement, prepared', 'select ?::int', ['1']);
echo "commit: "; try { var_dump($p->commit()); } catch (PDOException $e) { echo $e->getMessage(), "\n"; }
var_dump($p->inTransaction(), $p->query('select 1')->fetchColumn());
echo "#### a lock timeout\n";
$a = new PDO($dsn);
$b = new PDO($dsn);
$a->beginTransaction();
$a->exec('lock table perr.parent in access exclusive mode');
$b->exec("set lock_timeout = '200ms'");
err($b, 'lock timeout', 'select * from perr.parent', 'query');
err($b, 'lock timeout, prepared', 'select * from perr.parent where id = ?', ['1']);
$a->rollBack();
err($b, 'after the lock is released', 'select count(*) from perr.parent', 'query');
echo "#### statement timeout\n";
$b->exec("set statement_timeout = '100ms'");
err($b, 'statement timeout', 'select pg_sleep(1)', 'query');
$b->exec("set statement_timeout = 0");
echo "#### notices\n";
var_dump($p->exec("do \$\$ begin raise notice 'a notice %', 1; raise warning 'a warning'; raise info 'an info'; end \$\$"));
var_dump($p->query("select 1 as a")->fetchAll(PDO::FETCH_NUM));
var_dump($p->exec('drop table if exists perr.nosuch'));
var_dump($p->errorInfo());
$p->exec("set client_min_messages = 'debug1'");
var_dump($p->exec("do \$\$ begin raise debug 'a debug'; end \$\$"));
echo "#### errors in silent mode\n";
$p->setAttribute(PDO::ATTR_ERRMODE, PDO::ERRMODE_SILENT);
var_dump($p->exec("do \$\$ begin raise exception 'quiet' using errcode = 'WH002', detail = 'd', hint = 'h'; end \$\$"), $p->errorCode(), $p->errorInfo());
$s = $p->prepare('select ?::int');
var_dump($s->execute(['x']), $s->errorCode(), $s->errorInfo(), $p->errorCode());
$p->exec('drop schema perr cascade');
