<?php
$a = str_repeat('x', 20 * 1024 * 1024);
$b = str_repeat('y', 10 * 1024 * 1024); // refused here
echo strlen($a) + strlen($b), "\n";
