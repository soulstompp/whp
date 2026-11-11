<?php
echo "a\n";
$n = "this";
$$n = 1; // refused here
var_dump($$n);
echo "b\n";
