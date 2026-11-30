<?php
echo "a\n";
$GLOBALS[5] = 1;
echo "b\n";
var_dump($GLOBALS[5]);
