<?php
class C {}
$keep = [];
$runs = 0;
for ($i = 0; $i < 100000; $i++) { $a = new C; $b = $a; unset($b); $keep[] = $a; $s = gc_status(); if ($s['runs'] !== $runs) { $runs = $s['runs']; echo "run ", $runs, " at i=", $i, " threshold=", $s['threshold'], " roots=", $s['roots'], "\n"; } }
$s = gc_status(); echo "end runs=", $s['runs'], " roots=", $s['roots'], " threshold=", $s['threshold'], "\n";
