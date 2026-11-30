<?php
$c = hash_init("md5");
echo "before\n";
$c->__unserialize([]); // refused here
