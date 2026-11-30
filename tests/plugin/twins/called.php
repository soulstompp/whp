<?php require __DIR__ . '/plugin.php';
// A plugin's static method is given the class it was called on, as `static` names it, and
// gives back an object of that class with no constructor run, as PDO::connect does: on the
// plugin's class itself a tall shelf is a TallShelf, on a page's class extending TallShelf one
// of that class, and on any other refused.
use WhpTest\Shelf;
use WhpTest\TallShelf;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
class Mine extends Shelf {
    public string $tag = 'mine';
    public function __construct() { echo "Mine's constructor\n"; }
    public static function viaParent() { return parent::open('plain'); }
    public static function viaSelf() { return self::open('plain'); }
    public static function viaStatic() { return static::open('plain'); }
}
class Yours extends Mine {}
class Tall extends TallShelf {
    public static function make() { return parent::open('tall'); }
}
foreach (['plain', 'tall'] as $kind) {
    echo get_class(Shelf::open($kind)), "\n";
}
$m = Mine::open('plain');
var_dump($m);
echo $m->put('cup'), ' ', $m->put('mug'), ' ', implode(',', $m->items()), ' ', $m->kind(), "\n";
echo get_class(Mine::viaParent()), ' ', get_class(Yours::viaParent()), ' ', get_class(Yours::viaSelf()), ' ', get_class(Yours::viaStatic()), "\n";
echo get_class($m::open('plain')), ' ', get_class($m->open('plain')), "\n";
$k = 'Yours';
echo get_class($k::open('plain')), "\n";
try { Mine::open('tall'); } catch (RuntimeException $e) { show($e); }
$t = Tall::open('tall');
echo get_class($t), ' ', $t->put('vase'), ' ', $t->height(), ' ', get_class(Tall::make()), "\n";
var_dump($t instanceof TallShelf, $t instanceof Shelf, TallShelf::open('tall') instanceof TallShelf);
try { TallShelf::open('plain'); } catch (RuntimeException $e) { show($e); }
try { Tall::open('plain'); } catch (RuntimeException $e) { show($e); }
$y = new Yours();
try { $y->put('x'); } catch (Error $e) { show($e); }
echo "end\n";
