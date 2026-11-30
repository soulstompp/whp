<?php
mt_srand(6);
$a = [];
for ($i = 0; $i < 8; $i++) {
    $a["k$i"] = $i;
}
unset($a['k1'], $a['k3']);
echo array_rand($a), "\n";
$a['n1'] = 1;
echo array_rand($a), "\n"; // refused here
