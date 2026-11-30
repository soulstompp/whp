<?php require __DIR__ . '/plugin.php';
// A plugin's wait: the page goes on with the future's value, or throws what it threw.
echo "before\n";
echo WhpTest\nap(20), "\n";
echo "between\n";
try {
    WhpTest\nap(5, 'late');
} catch (RuntimeException $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
$c = new WhpTest\Counter(3);
for ($i = 0; $i < 3; $i++) {
    echo WhpTest\nap($i), ' ', $c->add(), "\n";
}
function deep($n) { return $n === 0 ? WhpTest\nap(1) : deep($n - 1) + 1; }
echo deep(50), "\n";
try {
    WhpTest\nap(-1);
} catch (ValueError $e) {
    echo $e->getMessage(), "\n";
}
foreach ([4, 2] as $ms) {
    echo WhpTest\shout('nap '), WhpTest\nap($ms), "\n";
}
echo "after\n";
