<?php
// The driver's DSN: each key the manual names and libpq's own beside them, the user and password
// given as arguments beside the DSN's, and each connection that fails, with its whole text.
$base = 'host=127.0.0.1;port=28818;dbname=whp_pdo';
function open($dsn, $user = null, $pw = null, $opts = null) {
    echo "-- ", var_export($dsn, true), $user !== null || $pw !== null ? ' user=' . var_export($user, true) . ' password=' . var_export($pw, true) : '', "\n";
    try {
        $p = new PDO($dsn, $user, $pw, $opts);
        $r = $p->query("select current_user, current_database(), current_setting('application_name') as app, inet_server_port() as port,"
            . " current_setting('TimeZone') as tz, current_setting('search_path') as sp")->fetch(PDO::FETCH_ASSOC);
        $shown = [];
        foreach ($r as $k => $v) { $shown[] = "$k=" . var_export($v, true); }
        echo '   ', implode(' | ', $shown), "\n";
    } catch (Throwable $t) {
        echo '   ', get_class($t), ' code=', var_export($t->getCode(), true), "\n   message: ", var_export($t->getMessage(), true), "\n";
        if ($t instanceof PDOException) echo '   errorInfo: ', var_export($t->errorInfo, true), "\n";
    }
}
open("pgsql:$base;user=kenny");
open("pgsql:host=127.0.0.1 port=28818 dbname=whp_pdo user=kenny");
open("pgsql:$base", 'kenny');
open("pgsql:$base;user=kenny;password=anything");
open("pgsql:$base;user=nosuchrole", 'kenny');
open("pgsql:$base;user=kenny", 'nosuchrole');
open("pgsql:$base;user=kenny;password=a", null, 'b');
open("pgsql:$base;user=kenny;sslmode=disable");
open("pgsql:$base;user=kenny;sslmode=bogus");
open("pgsql:$base;user=kenny;application_name=whp probe");
open("pgsql:$base;user=kenny;application_name='whp probe'");
open("pgsql:$base;user=kenny;options='-c TimeZone=UTC -c search_path=pg_catalog'");
open("pgsql:$base;user=kenny;nosuchkey=1");
open("pgsql:$base;user=kenny;dbname=postgres;dbname=whp_pdo");
open("pgsql:host=localhost;port=28818;dbname=whp_pdo;user=kenny");
open("pgsql:host=127.0.0.1;port=abc;dbname=whp_pdo;user=kenny");
open("pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo_none;user=kenny");
open("pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=nosuchrole");
open("pgsql:$base;user=kenny", null, null, [PDO::ATTR_TIMEOUT => 3]);
open("pgsql:$base;user=kenny", null, null, [PDO::ATTR_PERSISTENT => false, PDO::ATTR_ERRMODE => PDO::ERRMODE_SILENT]);
open("pgsql:;;;$base;user=kenny");
open("pgsql: $base;user=kenny");
echo "-- Pdo\\Pgsql with another driver's DSN\n";
try { new Pdo\Pgsql('sqlite::memory:'); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
try { Pdo\Pgsql::connect('sqlite::memory:'); } catch (Throwable $t) { echo get_class($t), ': ', $t->getMessage(), "\n"; }
var_dump(get_class(PDO::connect("pgsql:$base;user=kenny")));
