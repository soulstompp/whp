<?php
$x = [1];
echo "a\n";
settype($x, "string"); // refused here
echo "b $x\n";
