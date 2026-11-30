<?php
$c = hash_init("md5");
hash_update($c, "a");
var_dump(count($c->__serialize())); // refused here
