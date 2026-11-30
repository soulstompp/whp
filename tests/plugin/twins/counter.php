<?php require __DIR__ . '/plugin.php';
// A plugin's class: its objects hold Rust state, freed when PHP frees the object, after its
// destructor, at PHP's moments.
$a = new WhpTest\Counter();
$b = new WhpTest\Counter(10);
echo $a->add(), ' ', $a->add(5), ' ', $b->value(), "\n";
var_dump($a);
var_dump($a instanceof WhpTest\Counter, get_class($b));
echo WhpTest\live(), "\n";
$c = $b->split();
echo $c->add(1), ' ', $b->value(), ' ', WhpTest\live(), "\n";
unset($b);
echo WhpTest\live(), "\n";
$a = null;
echo WhpTest\live(), "\n";
$list = [new WhpTest\Counter(1), new WhpTest\Counter(2)];
echo WhpTest\live(), "\n";
array_pop($list);
echo WhpTest\live(), "\n";
try {
    $x = clone $c;
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
try {
    new WhpTest\Counter('ten');
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
echo WhpTest\live(), "\n";
function make() {
    $t = new WhpTest\Counter(99);
    return $t->add(1);
}
echo make(), "\n";
$d = new WhpTest\Counter(7);
$d = new WhpTest\Counter(8);
echo WhpTest\live(), "\n";
echo "end\n";
