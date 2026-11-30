<?php
$x = 1e30;
echo "a\n";
settype($x, "int"); // refused here
echo "b $x\n";
