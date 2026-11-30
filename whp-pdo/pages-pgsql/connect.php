<?php
// Opening a PostgreSQL connection: new PDO, PDO::connect and Pdo\Pgsql, the DSN's keys beside the
// arguments, and one connection a PDO holds for its life.
$at = 'host=127.0.0.1;port=28818';
function who(PDO $p) {
    return get_class($p) . ' ' . implode(' ', $p->query('select current_user::text, current_database()::text')->fetch(PDO::FETCH_NUM));
}
function failed(Throwable $t) {
    echo get_class($t), ' code=', var_export($t->getCode(), true), ': ', $t->getMessage(), "\n";
}
$p = new PDO("pgsql:$at;dbname=whp_pdo", 'kenny');
echo who($p), "\n";
$q = PDO::connect("pgsql:$at;dbname=whp_pdo", 'kenny');
echo who($q), "\n";
echo who(new Pdo\Pgsql("pgsql:$at;dbname=whp_pdo", 'kenny')), "\n";
echo who(Pdo\Pgsql::connect("pgsql:$at;dbname=whp_pdo", 'kenny')), "\n";
echo who(new PDO("pgsql:$at;dbname=whp_pdo;user=kenny")), "\n";
echo who(new PDO("pgsql:$at;dbname=whp_pdo;user=kenny", 'nosuchrole')), "\n";
echo who(new PDO("pgsql: host=127.0.0.1 port=28818 dbname=whp_pdo ;", 'kenny')), "\n";
echo who(new PDO("pgsql:$at;dbname=whp_pdo;sslmode=disable", 'kenny', 'unused')), "\n";
echo who(new PDO("pgsql:$at;dbname=whp_pdo;password=unused", 'kenny', null, [])), "\n";
var_dump($p instanceof Pdo\Pgsql, $q instanceof Pdo\Pgsql, $q instanceof PDO);
class Db extends Pdo\Pgsql {}
echo who(Db::connect("pgsql:$at;dbname=whp_pdo", 'kenny')), "\n";
echo who(new Db("pgsql:$at;dbname=whp_pdo", 'kenny')), "\n";
try { new Pdo\Pgsql('sqlite::memory:'); } catch (Throwable $t) { failed($t); }
try { new Pdo\Sqlite("pgsql:$at;dbname=whp_pdo;user=kenny"); } catch (Throwable $t) { failed($t); }
try { Pdo\Pgsql::connect('sqlite::memory:'); } catch (Throwable $t) { failed($t); }
try { Pdo\Sqlite::connect("pgsql:$at;dbname=whp_pdo;user=kenny"); } catch (Throwable $t) { failed($t); }
var_dump(extension_loaded('pdo_pgsql'), phpversion('pdo_pgsql'), in_array('pgsql', pdo_drivers(), true));
var_dump(in_array('pgsql', PDO::getAvailableDrivers(), true));
// One connection for the PDO's life, and another for another PDO.
$a = $p->query('select pg_backend_pid()')->fetchColumn();
$b = $p->query('select pg_backend_pid()')->fetchColumn();
$c = $q->query('select pg_backend_pid()')->fetchColumn();
var_dump(is_int($a), $a === $b, $a !== $c);
echo "done\n";
