<?php
#[AllowDynamicProperties] class C { public static $made = 0; public static $dead = 0; public static $log = [];
  function __construct() { self::$made++; }
  function __destruct() { if (self::$dead++ === 0 || true) {} } }
$last = 0; $runs = 0;
for ($i = 0; $i < 200000; $i++) { $o = new C; $o->me = $o; unset($o); $s = gc_status(); if ($s['runs'] !== $runs) { $runs = $s['runs']; echo "run ", $runs, " at made=", C::$made, " threshold=", $s['threshold'], "\n"; } }
