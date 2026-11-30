<?php require __DIR__ . '/plugin.php';
// What a second extension adds to the first's class, as pdo_sqlite adds to PDO: constants read
// on the class and the classes extending it, and a method that answers a call on their objects
// though the class does not list it, which a page's class may declare as its own.
use WhpTest\Shelf;
use WhpTest\TallShelf;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
class Mine extends Shelf {}
class Counted extends Shelf {
    public function countItems(int $extra = 0): string { return 'counted ' . $extra; }
}
echo Shelf::WIDE, ' ', Shelf::TALL_LIMIT, ' ', TallShelf::TALL_LIMIT, ' ', Mine::TALL_LIMIT, ' ', constant('WhpTest\Shelf::TALL_LIMIT'), "\n";
var_dump(defined('WhpTest\Shelf::TALL_LIMIT'), defined('WhpTest\Shelf::OLD_LIMIT'), defined('WhpTest\Shelf::OLD'), defined('WhpTest\Shelf::NOPE'));
$s = new Shelf();
$s->put('one');
$s->put('two');
echo $s->countItems(), ' ', $s->COUNTITEMS(), ' ', $s->countitems(), "\n";
var_dump(method_exists($s, 'countItems'), method_exists('WhpTest\Shelf', 'countItems'));
$t = Shelf::open('tall');
$t->put('three');
echo $t->countItems(), ' ', $t->height(), "\n";
$m = new Mine();
echo $m->countItems(), "\n";
$c = new Counted();
echo $c->countItems(), ' ', $c->countItems(3), "\n";
$name = 'countItems';
echo $s->$name(), "\n";
try { Shelf::countItems(); } catch (Error $e) { show($e); }
try { $s->nope(); } catch (Error $e) { show($e); }
try { $s->countItems(1); } catch (ArgumentCountError $e) { show($e); }
echo "end\n";
