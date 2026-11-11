<?php
$a = new stdClass; $a->self = $a;
var_export($a); // refused here
echo "\nafter\n";
