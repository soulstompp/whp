<?php require __DIR__ . '/plugin.php';
// A plugin's object a page iterates: an IteratorAggregate whose iterator is the plugin's own
// Iterator.
$b = WhpTest\Bag::of('letters', ['a', 'b', 'c']);
foreach ($b as $k => $v) {
    echo "$k: $v\n";
}
foreach ($b as $v) {
    foreach ($b as $w) {
        echo $v, $w, ' ';
    }
}
echo "\n";
foreach ($b as $v) {
    if ($v === 'b') {
        break;
    }
    echo $v, "\n";
}
print_r(iterator_to_array($b));
echo iterator_count($b), "\n";
$it = $b->getIterator();
var_dump(get_class($it), $it instanceof Iterator, $it instanceof Traversable);
for ($it->rewind(); $it->valid(); $it->next()) {
    echo $it->key(), '=', $it->current(), "\n";
}
var_dump($it->valid(), $it->key(), $it->current());
$empty = new WhpTest\Bag();
foreach ($empty as $v) {
    echo "never\n";
}
echo count($empty), "\n";
echo "end\n";
