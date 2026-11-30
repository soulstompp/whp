<?php require __DIR__ . '/plugin.php';
// A plugin's own throwable class, extending one of PHP's: thrown by the plugin, made by the page,
// caught by its class and by its parent's.
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), ' (', var_export($e->getCode(), true), ")\n"; }
$b = WhpTest\Bag::of('small', ['x', 'y', 'z']);
try {
    $b->add('w');
} catch (WhpTest\Oops $e) {
    show($e);
    var_dump($e->detail, $e->getLine(), $e->getFile() === __FILE__);
}
try {
    WhpTest\Bag::of('big', ['a', 'b', 'c', 'd']);
} catch (RuntimeException $e) {
    show($e);
    var_dump($e instanceof WhpTest\Oops, $e instanceof Exception, $e instanceof Throwable);
}
try {
    WhpTest\oops('plain');
} catch (Exception $e) {
    show($e);
    var_dump($e->detail, $e->getPrevious());
}
try {
    WhpTest\oops('coded', 'E42');
} catch (WhpTest\Oops $e) {
    show($e);
}
$made = new WhpTest\Oops('made here', 5, new LogicException('before'));
show($made);
show($made->getPrevious());
var_dump($made->detail, $made->getLine());
$made->detail = ['set'];
var_dump($made->detail);
var_dump(get_parent_class($made), class_parents($made));
$dumped = (array) new WhpTest\Oops('dumped', 9);
unset($dumped["\0*\0file"]);
var_dump($dumped);
try {
    throw new WhpTest\Oops('by the page');
} catch (WhpTest\Oops $e) {
    show($e);
    echo $e->getLine(), "\n";
}
try {
    WhpTest\oops(code: 'NAMED', message: 'by name');
} catch (WhpTest\Oops $e) {
    show($e);
}
function deeper() {
    WhpTest\oops('deep');
}
try {
    deeper();
} catch (WhpTest\Oops $e) {
    echo $e->getTraceAsString(), "\n";
}
echo "end\n";
