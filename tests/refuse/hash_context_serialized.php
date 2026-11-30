<?php
$c = hash_init('md5');
hash_update($c, 'abc');
echo count($c->__serialize()), "\n";
$u = unserialize(serialize($c)); // refused here
hash_update($u, 'def');
echo hash_final($u), "\n";
