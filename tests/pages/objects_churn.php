<?php
class Churn { public $s; }
function churn($i) { $o = new Churn; $o->s = "abcdefghijklmno" . ($i % 10); return strlen($o->s); }
$sum = 0;
for ($i = 0; $i < 1000000; $i++) { $sum += churn($i); }
echo $sum, "\n";
$last = new Churn; echo spl_object_id($last), "\n";
