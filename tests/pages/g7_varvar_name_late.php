<?php
// $$name written: the variable naming it is read once the keys, and the value assigned, are.
function t1() { $a = null; $b = null; $n = 'a'; $$n = ($n = 'b'); var_dump($a, $b); }
function t2() { $a = null; $b = null; $n = 'a'; $$n['k'] = ($n = 'b'); var_dump($a, $b); }
function t3() { $a = null; $b = null; $n = 'a'; $$n[$n = 'b'] = 1; var_dump($a, $b); }
function t4() { $a = new stdClass; $b = new stdClass; $n = 'a'; $$n->p = ($n = 'b'); var_dump($a, $b); }
function t5() { $a = 'x'; $b = 'y'; $n = 'a'; $$n .= ($n = 'b'); var_dump($a, $b); }
function t6() { $a = ['k' => 'x']; $b = ['k' => 'y']; $n = 'a'; $$n['k'] .= ($n = 'b'); var_dump($a, $b); }
function t7() { $a = null; $b = null; $n = 'a'; ${$n . ''}['k'] = ($n = 'b'); var_dump($a, $b); }
function t8() { $a = null; $b = null; $n = 'a'; $$n['k']['j'] = ($n = 'b'); var_dump($a, $b); }
function t9() { $a = 1; $b = 2; $n = 'a'; $x = $$n + (($n = 'b') ? 0 : 0); var_dump($x); }
for ($i = 1; $i <= 9; $i++) {
    echo "t$i\n";
    ("t$i")();
}
