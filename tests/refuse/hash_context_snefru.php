<?php
$state = array_fill(0, 16, 0);
array_push($state, 24, 0, 3, str_pad('abc', 32, "\0"));
$d = hash_init('md5');
hash_final($d);
echo "read back\n";
$d->__unserialize(['snefru', 0, $state, 2, []]); // refused here
echo hash_final($d), "\n";
