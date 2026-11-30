<?php require __DIR__ . '/plugin.php';
// A page's class extending a plugin's class: its own methods beside the plugin's, the plugin's
// constructor reached through parent::__construct, and an object whose constructor never called
// it.
class Doubled extends WhpTest\Counter {
    public string $label = 'doubled';
    public function __construct(int $start) {
        echo "making\n";
        parent::__construct($start * 2);
    }
    public function twice(): int {
        return $this->value() * 2;
    }
}
class Lazy extends WhpTest\Counter {
    public function __construct() {}
}
class Plain extends WhpTest\Counter {}
$d = new Doubled(3);
echo $d->twice(), ' ', $d->add(4), ' ', $d->value(), "\n";
var_dump($d);
var_dump($d instanceof WhpTest\Counter, get_parent_class($d), get_class($d), class_parents($d));
echo WhpTest\live(), "\n";
$p = new Plain(5);
echo $p->add(), ' ', get_class($p->split()), "\n";
$l = new Lazy();
try { $l->add(1); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { $l->value(); } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { clone $d; } catch (Error $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { new Doubled('x'); } catch (TypeError $e) { echo get_class($e), "\n"; }
unset($d);
echo WhpTest\live(), "\n";
$l = null;
echo "end\n";
