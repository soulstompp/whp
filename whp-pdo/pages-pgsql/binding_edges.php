<?php
// The edges of PDO's statements on PostgreSQL: statements of nothing, placeholders beside names and
// literals, too few and too many values, the statement's name in the server's text, a variable
// bound and what execute() makes of it, each value converted to the parameter's type.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
function show($label, $r) { echo str_pad($label, 40), var_export($r, true), "\n"; }
function fail($label, Throwable $e) {
    echo str_pad($label, 40), get_class($e), ': ', $e->getMessage(), ' | code=', var_export($e->getCode(), true),
        ' info=', var_export($e instanceof PDOException ? $e->errorInfo : null, true), "\n";
}
try { $s = $p->prepare('  ;'); show('prepare empty, run', $s->execute()); } catch (Throwable $e) { fail('prepare empty, run', $e); }
try { $s = $p->prepare('-- c'); show('prepare comment, run', $s->execute()); } catch (Throwable $e) { fail('prepare comment, run', $e); }
try { $s = $p->prepare('  ;'); show('prepare empty', [$s->execute(), $s->columnCount(), $s->rowCount(), $s->fetchAll()]); } catch (Throwable $e) { fail('prepare empty', $e); }
try { show('exec empty', $p->exec(' ;')); } catch (Throwable $e) { fail('exec empty', $e); }
try { show('exec comment', $p->exec('-- c')); } catch (Throwable $e) { fail('exec comment', $e); }
try { show('exec ;;', $p->exec(';;')); } catch (Throwable $e) { fail('exec ;;', $e); }
try { $s = $p->prepare("select 'a\\', ?, 'b'"); $s->execute(['v']); show('plain backslash', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('plain backslash', $e); }
try { $s = $p->prepare("select current_query(), 'a\\' || ?"); $s->execute(['v']); show('plain backslash 2', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('plain backslash 2', $e); }
try { $s = $p->prepare("select current_query(), :1"); $s->execute([':1' => 'v']); show(':1 by :1', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail(':1 by :1', $e); }
try { $s = $p->prepare("select current_query(), :1x"); $s->execute([':1x' => 'v']); show(':1x', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail(':1x', $e); }
try { $s = $p->prepare("select current_query(), :a ||:b"); $s->execute(['a' => 'x', 'b' => 'y']); show('a:b', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('a:b', $e); }
try { $s = $p->prepare("select current_query(), 1 as x:y"); $s->execute(['y' => 'v']); show('x:y two', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('x:y two', $e); }
try { $s = $p->prepare("select ?::text, ?::text"); $s->execute(['a']); show('too few of 2', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('too few of 2', $e); }
try { $s = $p->prepare("select ?::text, ?::text"); $s->bindValue(2, 'b'); $s->execute(); show('too few of 2 by bind', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('too few of 2 by bind', $e); }
try { $s = $p->prepare('select $1::text'); $s->execute(); show('page $1 none', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('page $1 none', $e); }
try { $s = $p->prepare('select $1::text'); $s->execute(['a', 'b']); show('page $1 two given', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('page $1 two given', $e); }
try { $s = $p->prepare('select $2::text'); $s->execute(['a']); show('page $2 given one', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('page $2 given one', $e); }
try { $s = $p->prepare('select $1::text'); $s->execute(['a' => 'x']); show('page $1 named given', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('page $1 named given', $e); }
try { $s = $p->prepare('select ?::text'); $s->execute(); show('prepare ?, none bound', $s->fetchAll()); } catch (Throwable $e) { fail('prepare ?, none bound', $e); }
try { $s = $p->prepare('select ?::int + 1'); $y = 41; $s->bindParam(1, $y, PDO::PARAM_INT); $s->execute(); show('bindParam INT 41', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam INT 41', $e); }
try { $s = $p->prepare('select ?::bool'); $y = true; $s->bindParam(1, $y, PDO::PARAM_BOOL); $s->execute(); show('bindParam BOOL true', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam BOOL true', $e); }
try { $s = $p->prepare('select ?::bool'); $y = 7; $s->bindParam(1, $y, PDO::PARAM_BOOL); $s->execute(); show('bindParam BOOL 7', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam BOOL 7', $e); }
try { $s = $p->prepare('select ?::text'); $y = 'ab'; $s->bindParam(1, $y, PDO::PARAM_LOB); $s->execute(); show('bindParam LOB str', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam LOB str', $e); }
try { $s = $p->prepare('select ?::text'); $y = 5; $s->bindParam(1, $y, PDO::PARAM_LOB); $s->execute(); show('bindParam LOB int', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam LOB int', $e); }
try { $s = $p->prepare('select ?::text'); $y = 1.5; $s->bindParam(1, $y, PDO::PARAM_STR, 10); $s->execute(); show('bindParam STR float', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam STR float', $e); }
try { $s = $p->prepare('select ?::text'); $y = 5; $s->bindParam(1, $y, PDO::PARAM_STR, 4); $s->execute(); show('bindParam none int', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam none int', $e); }
try { $s = $p->prepare('select ?::text'); $y = 5; $s->bindParam(1, $y, PDO::PARAM_NULL); $s->execute(); show('bindParam null type', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('bindParam null type', $e); }
try { $s = $p->prepare('select ?::text'); $s->bindValue(1, 5, PDO::PARAM_STMT); show('bindValue STMT', [$s->execute(), $s->fetchColumn()]); } catch (Throwable $e) { fail('bindValue STMT', $e); }
try { $s = $p->prepare('select ?::text'); $s->bindValue(1, true, 99); show('bindValue 99', [$s->execute(), $s->fetchColumn()]); } catch (Throwable $e) { fail('bindValue 99', $e); }
try { $s = $p->prepare("select ?::int"); $s->execute(); show('name twice', null); } catch (Throwable $e) { fail('name twice', $e); }
try { $s = $p->prepare("select ?::int"); $s->execute(); show('name after', null); } catch (Throwable $e) { fail('name after', $e); }
try { $p->exec('select 1'); $s = $p->prepare("select ?::int"); $s->execute(); show('exec then', null); } catch (Throwable $e) { fail('exec then', $e); }
try { $p->query('select 1'); $s = $p->prepare("select ?::int"); $s->execute(); show('query then', null); } catch (Throwable $e) { fail('query then', $e); }
try { $s = $p->prepare("select ?::int"); try { $s->execute(); } catch (Exception $e) {} $s->execute(); show('same stmt twice', null); } catch (Throwable $e) { fail('same stmt twice', $e); }
try { $s = $p->prepare('select ?::int'); $s->execute([' 12 ']); show('int conv spaces', $s->fetchColumn()); } catch (Throwable $e) { fail('int conv spaces', $e); }
try { $s = $p->prepare('select ?::int'); $s->execute(['0x1A']); show('int conv hex', $s->fetchColumn()); } catch (Throwable $e) { fail('int conv hex', $e); }
try { $s = $p->prepare('select ?::int'); $s->execute(['99999999999']); show('int conv big', $s->fetchColumn()); } catch (Throwable $e) { fail('int conv big', $e); }
try { $s = $p->prepare('select ?::int'); $s->execute([1.5]); show('int conv float', $s->fetchColumn()); } catch (Throwable $e) { fail('int conv float', $e); }
try { $s = $p->prepare('select ?::bool'); $s->execute([true]); show('bool conv 1', $s->fetchColumn()); } catch (Throwable $e) { fail('bool conv 1', $e); }
try { $s = $p->prepare('select ?::bool'); $s->execute([false]); show('bool conv empty', $s->fetchColumn()); } catch (Throwable $e) { fail('bool conv empty', $e); }
try { $s = $p->prepare('select ?::date'); $s->execute(['2026-11-28']); show('date conv', $s->fetchColumn()); } catch (Throwable $e) { fail('date conv', $e); }
try { $s = $p->prepare('select ?::int, ?::date'); $s->execute(['x', 'y']); show('two bad', $s->fetchColumn()); } catch (Throwable $e) { fail('two bad', $e); }
try { $s = $p->prepare('select ?::text'); $s->execute(["\xff"]); show('bad utf8 text', $s->fetchColumn()); } catch (Throwable $e) { fail('bad utf8 text', $e); }
try { $s = $p->prepare('select ?::int'); $s->execute(["\xff"]); show('bad utf8 int', $s->fetchColumn()); } catch (Throwable $e) { fail('bad utf8 int', $e); }
try { $s = $p->prepare('select ?::text'); $s->execute(["a\0b"]); show('nul text', $s->fetchColumn()); } catch (Throwable $e) { fail('nul text', $e); }
try { $s = $p->prepare('select ?::int'); $s->bindValue(1, "\xff", PDO::PARAM_LOB); $s->execute(); show('lob bad utf8 to int', $s->fetchColumn()); } catch (Throwable $e) { fail('lob bad utf8 to int', $e); }
try { $s = $p->prepare('select ?::int'); $s->bindValue(1, "12", PDO::PARAM_LOB); $s->execute(); show('lob into int', $s->fetchColumn()); } catch (Throwable $e) { fail('lob into int', $e); }
try { $s = $p->prepare("select encode(?::bytea, 'hex')"); $s->bindValue(1, "a\\000b", PDO::PARAM_LOB); $s->execute(); show('lob into bytea', $s->fetchColumn()); } catch (Throwable $e) { fail('lob into bytea', $e); }
try { $s = $p->prepare("select encode(?::bytea, 'hex')"); $s->bindValue(1, "a\\000b"); $s->execute(); show('str into bytea', $s->fetchColumn()); } catch (Throwable $e) { fail('str into bytea', $e); }
try { show('lastInsertId none', $p->lastInsertId()); } catch (Throwable $e) { fail('lastInsertId none', $e); }
try { show('errorInfo after', $p->errorInfo()); } catch (Throwable $e) { fail('errorInfo after', $e); }
try { show(':x:y both', q($p, ':x:y', ['x' => 'a', 'y' => 'b'])); } catch (Throwable $e) { fail(':x:y both', $e); }
try { show(':x :y', q($p, ':x || :y', ['x' => 'a', 'y' => 'b'])); } catch (Throwable $e) { fail(':x :y', $e); }
try { show('(:x):y', q($p, '(:x)||:y', ['x' => 'a', 'y' => 'b'])); } catch (Throwable $e) { fail('(:x):y', $e); }
try { show(':x:y:z', q($p, ':x:y:z', ['x' => 'a'])); } catch (Throwable $e) { fail(':x:y:z', $e); }
try { show('?:y', q($p, '?:y', ['a'])); } catch (Throwable $e) { fail('?:y', $e); }
try { show(':é', q($p, ':é', ['é' => 'a'])); } catch (Throwable $e) { fail(':é', $e); }
try { $s = $p->prepare('select 1 as a$b, ?::text'); $s->execute(['v']); show('a$b ?', $s->fetch(PDO::FETCH_NUM)); } catch (Throwable $e) { fail('a$b ?', $e); }
try { show('$a$ ? $a$', q($p, '$a$ ? $a$ || ?', ['v'])); } catch (Throwable $e) { fail('$a$ ? $a$', $e); }
try { show('$ ?', q($p, "'\$' || ?", ['v'])); } catch (Throwable $e) { fail('$ ?', $e); }
try { show('e-string upper', q($p, "E'\\'' || ?", ['v'])); } catch (Throwable $e) { fail('e-string upper', $e); }
try { show('ident e-string', q($p, "1 as e, 'x\\' || ?", ['v'])); } catch (Throwable $e) { fail('ident e-string', $e); }
try { show('-- in string', q($p, "'--' || ?", ['v'])); } catch (Throwable $e) { fail('-- in string', $e); }
try { show('/* unterminated', q($p, "? /* ?", ['v'])); } catch (Throwable $e) { fail('/* unterminated', $e); }
try { show('unterminated string', q($p, "? || 'abc", ['v'])); } catch (Throwable $e) { fail('unterminated string', $e); }
try { show('? after name', q($p, "1 as a?", ['v'])); } catch (Throwable $e) { fail('? after name', $e); }
try { $s = $p->prepare('select ?::text'); $y = true; $s->bindParam(1, $y, PDO::PARAM_LOB); $s->execute(); show('LOB bool var', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('LOB bool var', $e); }
try { $s = $p->prepare('select ?::text'); $y = true; $s->bindParam(1, $y, PDO::PARAM_INT); $s->execute(); show('INT bool var', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('INT bool var', $e); }
try { $s = $p->prepare('select ?::text'); $y = false; $s->bindParam(1, $y, PDO::PARAM_STMT); $s->execute(); show('STMT bool var', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('STMT bool var', $e); }
try { $s = $p->prepare('select ?::text'); $y = false; $s->bindParam(1, $y, PDO::PARAM_STR, 3); $s->execute(); show('STR bool var maxlen', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('STR bool var maxlen', $e); }
try { $s = $p->prepare('select ?::text'); $y = 0.5; $s->bindParam(1, $y, PDO::PARAM_INT); $s->execute(); show('float var INT', [$s->fetchColumn(), $y]); } catch (Throwable $e) { fail('float var INT', $e); }
try { $s = $p->prepare('select ?::text'); $y = 7; $s->bindParam(1, $y, PDO::PARAM_INT); $s->execute(); $a = $y; $s->execute(); show('execute twice var', [$a, $y]); } catch (Throwable $e) { fail('execute twice var', $e); }
try { $s = $p->prepare('select :a::text'); show('bindValue unknown name', $s->bindValue(':b', 1)); } catch (Throwable $e) { fail('bindValue unknown name', $e); }
try { $s = $p->prepare('select ?::text'); show('bindValue pos 2', $s->bindValue(2, 1)); } catch (Throwable $e) { fail('bindValue pos 2', $e); }
try { $s = $p->prepare('select ?::text'); show('bindValue name on ?', $s->bindValue(':a', 1)); } catch (Throwable $e) { fail('bindValue name on ?', $e); }
try { $s = $p->prepare('select :a::text'); show('bindValue pos on named', [$s->bindValue(1, 'x'), $s->execute(), $s->fetchColumn()]); } catch (Throwable $e) { fail('bindValue pos on named', $e); }
try { $s = $p->prepare('select :a::text'); show('bindValue pos 2 on named', $s->bindValue(2, 'x')); } catch (Throwable $e) { fail('bindValue pos 2 on named', $e); }
try { $s = $p->prepare('select 1'); show('bindValue none stmt', $s->bindValue(1, 'x')); } catch (Throwable $e) { fail('bindValue none stmt', $e); }
try { $s = $p->prepare('select :a::text'); $v = 1; show('bindParam unknown', $s->bindParam(':b', $v)); } catch (Throwable $e) { fail('bindParam unknown', $e); }
try { $s = $p->prepare('select :a::text'); $s->execute(['x']); show('execute pos on named', $s->fetchColumn()); } catch (Throwable $e) { fail('execute pos on named', $e); }
try { $s = $p->prepare('select :a::text'); $s->execute(['a' => 'x', ':a' => 'y']); show('execute named a and :a', $s->fetchColumn()); } catch (Throwable $e) { fail('execute named a and :a', $e); }
try { $s = $p->prepare('select 1'); show('rowCount before exec', [$s->rowCount(), $s->columnCount()]); } catch (Throwable $e) { fail('rowCount before exec', $e); }
try { $p->exec('select 1'); show('errorInfo exec ok', $p->errorInfo()); } catch (Throwable $e) { fail('errorInfo exec ok', $e); }
try { show('quote scs', [$p->quote("a'b\\c"), $p->quote("x", PDO::PARAM_LOB), $p->quote("a\0b"), $p->quote("\xff")]); } catch (Throwable $e) { fail('quote scs', $e); }
