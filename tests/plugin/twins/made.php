<?php require __DIR__ . '/plugin.php';
// A plugin's static method reading and writing a static property from Rust, of the class it was
// called on; objects of the page's classes a plugin gives back, their properties given values
// and their constructors run, before or after; and a constructor that waits on the host.
use WhpTest\Holder;
use WhpTest\Slow;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
class Point {
    public $x = 0;
    protected $y = 0;
    private $z = 0;
    public function __construct($tag = 'none') {
        echo "constructed $tag with x=", var_export($this->x, true), "\n";
    }
    public function z() { return $this->z; }
}
class Plain {
    public $a;
}
class More extends Holder {
}
var_dump(Holder::$made, Holder::tally(), Holder::tally(5), Holder::$made);
Holder::$made = 10;
var_dump(More::tally(), Holder::$made, More::$made);
$p = Holder::make('Point', ['first'], ['x' => 1, 'y' => 2, 'z' => 3]);
var_dump($p, $p->z());
$q = Holder::make('Point', ['late'], ['x' => 4], true);
var_dump($q);
var_dump(Holder::make('Plain', [], ['a' => [1, 2]]));
var_dump(Holder::make('stdClass', [], ['made' => 'here', 'n' => 1]));
echo "before\n";
$s = new Slow(5);
echo "after\n";
var_dump($s->waited(), $s);
try { new Slow(-1); } catch (ValueError $e) { show($e); }
$t = [new Slow(1), new Slow(2)];
var_dump($t[0]->waited() + $t[1]->waited());
echo "end\n";
