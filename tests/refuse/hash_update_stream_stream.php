<?php
$c = hash_init("md5");
echo "before\n";
var_dump(hash_update_stream($c, STDIN, 0)); // refused here
