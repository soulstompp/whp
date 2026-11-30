<?php
// A PDOException no one catches ends the page as PHP's fatal error, exit status 255.
$p = new PDO('sqlite::memory:');
echo "before\n";
$p->query('select * from missing');
echo "after\n";
