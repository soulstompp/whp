<?php
$x = 1;
echo "a\n";
settype($x, "resource"); // refused here
echo "b\n";
