<?php
for ($i = 0; $i < 3; $i++) { static $z = 0; $z++; echo $z; } echo "\n";
$w = 0; while ($w < 2) { static $y = 10; $y++; echo $y; $w++; } echo "\n";
function f() { for ($i = 0; $i < 3; $i++) { static $q = 0; $q++; } return $q; }
echo f(), f(), "\n";
include 'inc/static_loop_inc.php'; include 'inc/static_loop_inc.php';
