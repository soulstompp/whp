<?php require __DIR__ . '/plugin.php';
// Named arguments to a plugin's functions, methods, constructors and static methods, by the
// names the plugin declares.
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
echo WhpTest\greet(name: 'a', times: 2), "\n";
echo WhpTest\greet('b', times: 1), "\n";
echo WhpTest\greet(times: 2, name: 'c'), "\n";
echo WhpTest\greet(name: 'd'), "\n";
try { WhpTest\greet(times: 2); } catch (Throwable $e) { show($e); }
try { WhpTest\greet('a', nope: 2); } catch (Throwable $e) { show($e); }
try { WhpTest\greet('a', name: 'b'); } catch (Throwable $e) { show($e); }
try { WhpTest\greet(name: []); } catch (Throwable $e) { show($e); }
try { WhpTest\live(x: 1); } catch (Throwable $e) { show($e); }
var_dump(WhpTest\kinds(1, 2.5, true, s: 'x'));
var_dump(WhpTest\kinds(b: false, f: 1, i: 3));
try { WhpTest\kinds(1, s: 'x', b: true); } catch (Throwable $e) { show($e); }
$args = ['name' => 'spread', 'times' => 2];
echo WhpTest\greet(...$args), "\n";
$c = new WhpTest\Counter(start: 5);
echo $c->add(by: 3), ' ', $c->add(), "\n";
try { $c->add(nope: 3); } catch (Throwable $e) { show($e); }
try { new WhpTest\Counter(begin: 3); } catch (Throwable $e) { show($e); }
try { $c->value(by: 1); } catch (Throwable $e) { show($e); }
$b = WhpTest\Bag::of(items: ['p', 'q'], name: 'named');
echo $b->name, ' ', count($b), ' ', $b->add(item: 'r'), "\n";
try { WhpTest\Bag::of(items: []); } catch (Throwable $e) { show($e); }
try { $b->add(thing: 's'); } catch (Throwable $e) { show($e); }
echo "end\n";
