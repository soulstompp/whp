<?php
// An enum that is JsonSerializable is written as it says; an object whose constructor's
// arguments threw is never destroyed; property_exists() finds a private one of the running code's
// class on an object; a property made on the object by a parent's private name is that one's
// shadow; Random's classes take no property made on them; clone() with properties throws for a
// reference among them and a name starting with NUL; a readonly property may be unset once in
// __clone.
enum B: string implements JsonSerializable
{
    case X = 'x';
    public function jsonSerialize(): mixed
    {
        return 'J' . $this->value;
    }
}
enum N implements JsonSerializable
{
    case Y;
    public function jsonSerialize(): mixed
    {
        return [$this->name];
    }
}
enum Plain
{
    case Z;
}
var_dump(json_encode(B::X), json_encode([N::Y, B::X]), json_encode(Plain::Z), json_last_error_msg());
function t()
{
    throw new Exception('T');
}
function e()
{
    echo "evaluated\n";
    return 1;
}
class D
{
    function __construct($a = 0)
    {
        echo "ctor\n";
    }
    function __destruct()
    {
        echo "dtor\n";
    }
}
class NoCtor
{
    function __destruct()
    {
        echo "dtor NoCtor\n";
    }
}
try {
    $x = new D(t());
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
try {
    $x = new D(1, t());
} catch (Exception $e) {
    echo $e->getMessage(), "\n";
}
$x = new NoCtor(e());
unset($x);
class Sup
{
    private $foo;
    private static $sp;
    protected $pr;
    function in()
    {
        var_dump(property_exists($this, 'foo'), property_exists('Sub', 'foo'), property_exists($this, 'sp'));
    }
}
class Sub extends Sup
{
    private $own;
}
$s = new Sub;
var_dump(property_exists($s, 'foo'), property_exists('Sub', 'foo'), property_exists('Sub', 'pr'), property_exists('Sub', 'own'));
$s->in();
#[AllowDynamicProperties]
class T
{
    private $prop = "T";
    protected $q = 'q';
    function run()
    {
        foreach ($this as $k => $v) {
            echo "$k => $v\n";
        }
        var_dump(get_object_vars($this));
    }
}
#[AllowDynamicProperties]
class U extends T
{
}
$u = new U;
$u->prop = "U";
$u->z = 1;
$u->run();
foreach ($u as $k => $v) {
    echo "$k => $v\n";
}
var_dump(get_object_vars($u));
foreach ([new \Random\Engine\Xoshiro256StarStar(1), new \Random\Engine\Mt19937(1), new \Random\Randomizer(), new Random\RandomException("x")] as $o) {
    try {
        $o->with = 1;
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
    try {
        clone($o, ['w2' => 1]);
    } catch (Error $e) {
        echo get_class($e), ": ", $e->getMessage(), "\n";
    }
}
$r = 1;
$w = ['a' => 1, 'x' => &$r, 'b' => 2];
try {
    var_dump(clone(new stdClass, $w));
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
try {
    var_dump(clone(new stdClass, ["a" => 1, "\0x" => 2, "c" => 3]));
} catch (Error $e) {
    echo $e->getMessage(), "\n";
}
unset($r);
var_dump(clone(new stdClass, $w));
class Ro
{
    public function __construct(public readonly stdClass $bar, public readonly int $n = 1)
    {
    }
    public function __clone()
    {
        unset($this->bar);
        var_dump($this);
        $this->bar = new stdClass();
        try {
            $this->bar = new stdClass();
        } catch (Error $e) {
            echo $e->getMessage(), "\n";
        }
        $this->n = 2;
        try {
            unset($this->n);
        } catch (Error $e) {
            echo $e->getMessage(), "\n";
        }
    }
}
$ro = new Ro(new stdClass());
$ro2 = clone $ro;
var_dump($ro, $ro2);
