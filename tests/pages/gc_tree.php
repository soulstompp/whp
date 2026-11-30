<?php
#[AllowDynamicProperties] class N { public static $dead = 0; public static $made = 0; function __construct() { self::$made++; } function __destruct() { self::$dead++; } }
function page() { $p = new N; $p->kids = []; for ($k = 0; $k < 3; $k++) { $c = new N; $c->parent = $p; $p->kids[] = $c; } }
for ($i = 0; $i < 5000; $i++) { page(); if (N::$dead > 0) { echo "first deaths after call ", $i, " made=", N::$made, " dead=", N::$dead, "\n"; break; } }
$s = gc_status(); echo "runs=", $s['runs'], " threshold=", $s['threshold'], "\n";
