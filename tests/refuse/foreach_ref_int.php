<?php
$i = 3;
echo "a\n";
foreach ($i as &$v) {} // refused here
echo "b\n";
