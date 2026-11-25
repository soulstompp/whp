<?php
class Item { public $s; }
function make($i) { $o = new Item; $o->s = "abcdefghijklmno" . ($i % 10); return $o; }
$all = [];
for ($i = 0; $i < 100000; $i++) { $all[] = make($i); }
echo count($all), " ", $all[0]->s, " ", $all[99999]->s, " ", spl_object_id($all[99999]), "\n";
