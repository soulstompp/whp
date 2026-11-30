<?php
class C {}
$keep = [];
for ($i = 0; $i < 30000; $i++) { $a = new C; $b = $a; unset($b); $keep[] = $a; }
$s = gc_status(); echo "noncyc runs=", $s['runs'], " roots=", $s['roots'], "\n";
