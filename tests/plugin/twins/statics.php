<?php require __DIR__ . '/plugin.php';
// A plugin's static properties, as PHP has a class's: typed, nullable and untyped, read,
// written and counted, shared with the classes extending it that do not declare one again, and
// each request's own.
use WhpTest\Shelf;
use WhpTest\TallShelf;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
class Mine extends Shelf {
    public static int $made = 100;
    public static function bump() { return ++static::$made . ' ' . ++self::$made . ' ' . ++parent::$made; }
}
class Other extends Shelf {
    public static function label() { return static::$label ?? 'none'; }
}
var_dump(Shelf::$made, Shelf::$label, Shelf::$note);
Shelf::$made++;
Shelf::$made += 5;
Shelf::$label = 'oak';
Shelf::$note = [1, 2];
var_dump(Shelf::$made, TallShelf::$made, Other::$made, Mine::$made);
echo Mine::bump(), ' ', Shelf::$made, ' ', Other::label(), "\n";
var_dump(isset(Shelf::$label), isset(Shelf::$nope), empty(Shelf::$made), Shelf::$note[1]);
$r = &Shelf::$note;
$r = 'pine';
echo Shelf::$note, ' ', TallShelf::$note, "\n";
unset($r);
$name = 'made';
echo Shelf::$$name, ' ', Shelf::${'label'}, "\n";
try { Shelf::$made = 'many'; } catch (TypeError $e) { show($e); }
try { Shelf::$label = []; } catch (TypeError $e) { show($e); }
Shelf::$made = '7';
var_dump(Shelf::$made);
try { echo Shelf::$nope; } catch (Error $e) { show($e); }
$s = Shelf::open('plain');
var_dump($s::$made, $s instanceof Shelf);
echo "end\n";
