<?php
$x = 1;
echo "a\n";
settype($x, "object");
echo "b\n";
var_dump($x);
