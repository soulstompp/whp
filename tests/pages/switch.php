<?php
// switch, from probes/oracle-m3/switch.php: == against each case in order, the cases evaluated
// lazily and the subject once, default wherever it sits, break and continue counting the switch.
function s($x) { switch ($x) { case 1: return "int1"; case "1.0": return "str1.0"; case 1.5: return "1.5"; case "abc": return "abc"; case null: return "null"; default: return "default"; } }
foreach ([1, "1", 1.0, "1.0", "01", 1.5, "1.5", "abc", 0, "", null, false, true, "0", [], INF] as $v) { echo var_export($v, true), " => ", s($v), "\n"; }
function c($v) { echo "c$v "; return $v; }
switch (2) { case c(1): echo "one"; break; case c(2): echo "two"; break; case c(3): echo "three"; }
echo "\n";
function subj() { echo "subj "; return 3; }
switch (subj()) { case 1: case 2: echo "lo"; break; case 3: case 4: echo "hi"; break; } echo "\n";
switch (5) { } echo "empty\n";
switch (5) { default: echo "d"; case 5: echo "5"; } echo "\n";
for ($i = 0; $i < 3; $i++) { switch ($i) { case 1: break 2; } echo $i; } echo "\n";
$k = 0; while ($k < 5) { $k++; switch ($k) { case 2: continue 2; case 4: break 2; } echo $k; } echo "\n";
switch (true) { case 1 > 2: echo "a"; break; case 2 > 1: echo "b"; break; } echo "\n";
switch ("") { case null: echo "null"; break; case "": echo "empty"; break; } echo "\n";
switch (1) { case 1: { echo "block"; } } echo "\n";
