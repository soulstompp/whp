<?php
$c = hash_init('md5');
hash_update($c, 'abc');
$s = $c->__serialize();
$s[4] = ['seen' => 1];
$d = hash_init('md5');
hash_final($d);
echo "read back\n";
$d->__unserialize($s); // refused here
echo hash_final($d), "\n";
