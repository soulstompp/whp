<?php
$i = 5;
echo "a\n";
$r = &$i[0]; // refused here
echo "b\n";
