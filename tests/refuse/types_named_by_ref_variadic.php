<?php
function rr(&...$xs) { }
echo "a\n";
$v = 1; rr(k: $v); // refused here
var_dump($v);
