<?php require __DIR__ . '/plugin.php';
// A plugin's class as PHP's own: its constants, a static method, its properties, its parent and
// interfaces, as the printers and the class functions see them.
use WhpTest\Bag;
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
echo Bag::LIMIT, ' ', Bag::KIND, ' ', constant('WhpTest\Bag::LIMIT'), "\n";
var_dump(defined('WhpTest\Bag::KIND'), defined('LIMIT'), defined('WhpTest\LIMIT'));
$b = Bag::of('fruit', ['apple', 'pear']);
var_dump($b);
print_r($b);
echo "\n";
var_export($b);
echo "\n";
echo $b->name, ' ', $b::KIND, ' ', count($b), ' ', $b->count(), ' ', $b, "\n";
var_dump($b->note, isset($b->name), isset($b->note), $b instanceof Countable);
var_dump($b instanceof IteratorAggregate, $b instanceof Traversable, $b instanceof Stringable);
var_dump(class_implements($b), get_parent_class($b), get_class($b));
var_dump(method_exists($b, 'add'), method_exists('WhpTest\Bag', 'of'));
$b->note = 'ripe';
echo $b->note, "\n";
try { $b->name = 'veg'; } catch (Error $e) { show($e); }
try { $b->note = []; } catch (TypeError $e) { show($e); }
$e = new Bag();
var_dump($e, count($e));
try { echo $e->name; } catch (Error $x) { show($x); }
echo $e->add('one'), $e->add('two'), ' ', $e, "\n";
try { Bag::of(); } catch (Throwable $x) { show($x); }
try { Bag::of('x', [1]); } catch (Throwable $x) { show($x); }
try { $b->count(1); } catch (Throwable $x) { show($x); }
try { clone $b; } catch (Throwable $x) { show($x); }
echo "end\n";
