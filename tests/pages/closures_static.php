<?php
// Static closures, $this and binding.
echo "1: "; $f = static function () { return 1; }; echo $f(), "\n";
echo "2: "; $f = static fn() => 2; echo $f(), "\n";
echo "3: "; $x = 3; $f = static function () use ($x) { return $x; }; echo $f(), "\n";
echo "4: "; $x = 4; $f = static fn() => $x; echo $f(), "\n";
echo "5: "; class C1 { function get() { return function () { return isset($this) ? "this" : "none"; }; } } echo (new C1)->get()(), "\n";
echo "6: "; class C2 { function get() { return static function () { return isset($this) ? "this" : "none"; }; } } echo (new C2)->get()(), "\n";
echo "7: "; class C3 { public $v = 7; function get() { return fn() => $this->v; } } echo (new C3)->get()(), "\n";
echo "8: "; class C4 { function get() { return static fn() => isset($this) ? "this" : "none"; } } echo (new C4)->get()(), "\n";
echo "9: "; $f = function () { return isset($this) ? "this" : "none"; }; echo $f(), "\n";
echo "10: "; class C5 { static function get() { return function () { return static::class; }; } } echo C5::get()(), "\n";
echo "11: "; class C6 { private $p = 11; } $f = function () { return $this->p; }; echo Closure::bind($f, new C6, C6::class)(), "\n";
echo "12: "; class C7 { private $p = 12; } $f = function () { return $this->p; }; echo $f->call(new C7), "\n";
echo "13: "; class C8 { private $p = 13; } $f = function () { return $this->p; }; $g = $f->bindTo(new C8, C8::class); echo $g(), "\n";
echo "14: "; class C9 { private static $s = 14; } $f = static function () { return self::$s; }; echo Closure::bind($f, null, C9::class)(), "\n";
