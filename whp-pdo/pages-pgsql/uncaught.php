<?php
// A PDOException no one catches ends the page as PHP's fatal error, exit status 255.
$dsn = 'pgsql:host=127.0.0.1;port=28818;dbname=whp_pdo;user=kenny';
$p = new PDO($dsn);
echo "before\n";
$s = $p->prepare('select * from missing');
$s->execute();
echo "after\n";
