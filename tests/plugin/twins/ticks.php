<?php require __DIR__ . '/plugin.php';
// A plugin's class iterated as PHP's own classes are: foreach over it from where it stands, a
// second foreach going on where the first stopped, its iterator, which stands on its first value
// once it is made and cannot be rewound once it has moved, and the walks of iterator_to_array()
// and iterator_count().
use WhpTest\Ticks;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
$t = new Ticks(4);
foreach ($t as $k => $v) {
    echo "$k => $v\n";
    if ($v === 10) {
        break;
    }
}
echo $t->left(), " left\n";
foreach ($t as $k => $v) {
    echo "$k => $v\n";
}
foreach ($t as $k => $v) {
    echo "never\n";
}
$t = new Ticks(3);
$it = $t->getIterator();
var_dump($it instanceof Iterator, $it instanceof Traversable, $t->left());
var_dump($it->valid(), $it->key(), $it->current());
$it->rewind();
$it->next();
var_dump($it->key(), $it->current());
try { $it->rewind(); } catch (Error $e) { show($e); }
$it->next();
$it->next();
var_dump($it->valid(), $it->key(), $it->current());
$it->next();
var_dump($it->valid());
unset($t);
var_dump($it->valid());
var_dump(iterator_to_array(new Ticks(3)), iterator_count(new Ticks(5)));
$t = new Ticks(2);
foreach ($t as $a) {
    foreach ($t as $b) {
        echo "$a $b\n";
    }
}
var_dump($t instanceof IteratorAggregate, $t instanceof Iterator);
echo "end\n";
