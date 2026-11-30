<?php
$i = 3;
echo "a\n";
foreach ($i as &$v) {}
echo "b\n";
