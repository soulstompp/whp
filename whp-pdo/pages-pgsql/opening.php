<?php
// Opening a connection: new PDO, PDO::connect, the driver's class, and the DSNs that fail first.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$nouser = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo';
function show($what) {
    echo is_object($what) ? 'object ' . get_class($what) : var_export($what, true), "\n";
}
function failed(Throwable $t) {
    echo get_class($t), ' code=', var_export($t->getCode(), true), ': ', $t->getMessage(), "\n";
}
show(new PDO($dsn));
show(PDO::connect($dsn));
show(new Pdo\Pgsql($dsn));
show(Pdo\Pgsql::connect($dsn));
show(new PDO($nouser, 'kenny', null, [PDO::ATTR_ERRMODE => PDO::ERRMODE_SILENT]));
show(new PDO($dsn, null, null, [12345 => 1]));
foreach (['PGSQL:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny', 'nope:x', 'pgsql', ''] as $d) {
    try { show(new PDO($d)); } catch (Throwable $t) { failed($t); }
}
try { show(PDO::connect('sqlite::memory:')); } catch (Throwable $t) { failed($t); }
try { show(new PDO($dsn, null, null, [PDO::ATTR_ERRMODE => 99])); } catch (Throwable $t) { failed($t); }
try { show(new PDO('pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo_none;user=kenny')); } catch (PDOException $e) { failed($e); var_dump($e->errorInfo); }
class Db extends PDO {}
class Pg extends Pdo\Pgsql {}
try { show(Db::connect($dsn)); } catch (Throwable $t) { failed($t); }
show(Pg::connect($dsn));
show(new Db($dsn));
$l = Pg::connect($dsn);
var_dump($l instanceof PDO, $l instanceof Pdo\Pgsql, $l instanceof Pg);
var_dump(pdo_drivers(), PDO::getAvailableDrivers());
$p = new PDO($dsn);
var_dump($p);
var_dump($p->query('select 1 as a'));
echo "done\n";
