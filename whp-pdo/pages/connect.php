<?php
// Opening a connection: new PDO, PDO::connect, the driver's class, and the DSNs that fail first.
function show($what) {
    echo is_object($what) ? 'object ' . get_class($what) : var_export($what, true), "\n";
}
function failed(Throwable $t) {
    echo get_class($t), ' code=', var_export($t->getCode(), true), ': ', $t->getMessage(), "\n";
}
show(new PDO('sqlite::memory:'));
show(PDO::connect('sqlite::memory:'));
show(new Pdo\Sqlite('sqlite::memory:'));
show(Pdo\Sqlite::connect('sqlite::memory:'));
show(new PDO('sqlite::memory:', 'user', 'pw', [PDO::ATTR_ERRMODE => PDO::ERRMODE_SILENT]));
show(new PDO('sqlite::memory:', null, null, [12345 => 1]));
foreach (['SQLITE::memory:', 'mysql:host=127.0.0.1;dbname=x', 'pgsql:host=127.0.0.1', 'nope:x', 'sqlite', ''] as $dsn) {
    try { show(new PDO($dsn)); } catch (Throwable $t) { failed($t); }
}
try { show(PDO::connect('mysql:host=127.0.0.1')); } catch (Throwable $t) { failed($t); }
try { show(new PDO('sqlite::memory:', null, null, [PDO::ATTR_ERRMODE => 99])); } catch (Throwable $t) { failed($t); }
try { show(new PDO('sqlite:/nonexistent/dir/x.db')); } catch (PDOException $e) { failed($e); var_dump($e->errorInfo); }
class Db extends PDO {}
class Lite extends Pdo\Sqlite {}
try { show(Db::connect('sqlite::memory:')); } catch (Throwable $t) { failed($t); }
show(Lite::connect('sqlite::memory:'));
show(new Db('sqlite::memory:'));
$l = Lite::connect('sqlite::memory:');
var_dump($l instanceof PDO, $l instanceof Pdo\Sqlite, $l instanceof Lite);
var_dump(pdo_drivers(), PDO::getAvailableDrivers());
$p = new PDO('sqlite::memory:');
var_dump($p);
var_dump($p->query('select 1 as a'));
echo "done\n";
