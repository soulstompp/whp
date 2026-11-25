<?php
#[AllowDynamicProperties] class C { public static $made = 0; public static $first = 0; public static $dead = 0;
  function __construct() { self::$made++; }
  function __destruct() { self::$dead++; if (self::$first === 0) { self::$first = self::$made; } } }
for ($i = 0; $i < 30000; $i++) { $o = new C; $o->me = $o; unset($o); }
echo "first destructor when made=", C::$first, " dead=", C::$dead, "\n";
var_dump(gc_status()['runs']);
