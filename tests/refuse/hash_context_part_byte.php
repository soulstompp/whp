<?php
$c = hash_init('sha256');
hash_update($c, 'abc');
$s = $c->__serialize();
$s[2][8] = 25;
$d = hash_init('md5');
hash_final($d);
echo "read back\n";
$d->__unserialize($s); // refused here
echo hash_final($d), "\n";
