<?php
// A throw from a finally chains the throw it ends only where the two chains share no throwable;
// unset() of a static property throws once its class is found; a variable standing alone is never
// read; an @ ends with the level it began at only where the level now reports only fatal errors;
// a typed property that holds a reference stepped past its range is named as the reference's;
// gc_enable() and gc_disable() set zend.enable_gc.
function chain($e)
{
    $s = [];
    while ($e) {
        $s[] = $e->getMessage();
        $e = $e->getPrevious();
    }
    return implode(">", $s);
}
function run($f)
{
    try {
        $f();
    } catch (Exception $e) {
        echo chain($e), "\n";
    }
}
run(function () { $foo = new Exception("Foo"); try { throw new Exception("Bar", 0, $foo); } finally { throw $foo; } });
run(function () { $foo = new Exception("Foo"); try { throw new Exception("Bar", 0, $foo); } finally { throw new Exception("Dummy", 0, $foo); } });
run(function () { try { throw new Exception("Bar"); } finally { throw new Exception("Dummy"); } });
run(function () { $foo = new Exception("Foo"); try { throw new Exception("Bar", 0, $foo); } finally { throw new Exception("Dummy", 0, new Exception("Q")); } });
run(function () { $bar = new Exception("Bar"); try { throw $bar; } finally { throw $bar; } });
run(function () { $z = new Exception("Z"); $foo = new Exception("Foo", 0, $z); try { throw new Exception("Bar", 0, $foo); } finally { throw new Exception("Dummy", 0, $z); } });
run(function () { $foo = new Exception("Foo"); try { throw new Exception("Bar"); } finally { throw new Exception("Dummy", 0, $foo); } });
class C
{
    static private $p = 0;
    public static $q = [1];
}
foreach (['C', 'Nope'] as $cn) {
    try {
        unset($cn::$a);
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
try {
    unset(C::$p);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
unset(C::$q[0]);
var_dump(C::$q);
$n = 'zz';
try {
    unset(C::$$n);
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
$undefined;
($alsoUndefined);
echo "after\n";
error_reporting(E_ALL);
function z()
{
    error_reporting(0);
    throw new Exception();
}
function y()
{
    error_reporting(E_ALL & ~E_NOTICE);
    throw new Exception();
}
function q($l)
{
    error_reporting($l);
    return 1;
}
try {
    @z();
} catch (Exception $e) {
}
var_dump(error_reporting());
try {
    @y();
} catch (Exception $e) {
}
var_dump(error_reporting());
foreach ([0, 1, 2, 3, 4437, 4439] as $l) {
    error_reporting(E_ALL);
    @q($l);
    var_dump(error_reporting());
}
foreach ([0, 1, 2] as $b) {
    error_reporting($b);
    @q(0);
    var_dump(error_reporting());
    error_reporting($b);
    @q(E_ALL);
    var_dump(error_reporting());
}
error_reporting(E_ALL);
class Test
{
    public int $foo;
}
$test = new Test;
$test->foo = 0;
$ref =& $test->foo;
$test->foo = PHP_INT_MIN;
try {
    --$test->foo;
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
$test->foo = PHP_INT_MAX;
try {
    $test->foo++;
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
var_dump($test->foo);
gc_disable();
var_dump(gc_enabled(), ini_get('zend.enable_gc'));
gc_enable();
var_dump(gc_enabled(), ini_get('zend.enable_gc'));
function id($x)
{
    return $x;
}
function &ref_id(&$x)
{
    return $x;
}
class K
{
    static function &s(&$z)
    {
        return $z;
    }
}
$array = ['a', 'b', 'c'];
foreach (id($array) as &$v) {
    $v .= 'q';
}
unset($v);
foreach (ref_id($array) as &$v) {
    $v .= 'r';
}
unset($v);
foreach (K::s($array) as &$v) {
    $v .= 's';
}
unset($v);
$f = 'ref_id';
foreach ($f($array) as &$v) {
    $v .= 'f';
}
unset($v);
var_dump($array);
function inner($e)
{
    $t = $e->getTrace()[0];
    echo $e->getMessage(), " in ", $t['function'], " given ", strlen($t['args'][0]), "\n";
}
class H
{
    function __unset($p)
    {
        unset($this->$p);
    }
    function __set($p, $v)
    {
        $this->$p = $v;
    }
    function __get($p)
    {
        return $this->$p;
    }
}
$h = new H;
$p = "\0";
try {
    unset($h->$p);
} catch (Error $e) {
    inner($e);
}
try {
    $h->$p = 2;
} catch (Error $e) {
    inner($e);
}
try {
    var_dump($h->$p);
} catch (Error $e) {
    inner($e);
}
function str($n)
{
    try {
        str_replace("a", "b", "c", strlen($n));
    } catch (Error $e) {
        echo $e->getMessage(), "\n";
    }
}
str("d");
