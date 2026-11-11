<?php
$x = 1;
echo "a\n";
settype($x, "object"); // refused here
echo "b\n";
var_dump($x);
