<?php
echo "a\n";
$n = "GLOBALS";
var_dump($$n); // refused here
echo "b\n";
