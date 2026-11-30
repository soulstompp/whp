<?php
echo "before\n";
$x = lcg_value(); // refused here
echo $x < 1 ? "below one\n" : "not\n";
