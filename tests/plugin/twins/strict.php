<?php declare(strict_types=1); require __DIR__ . '/plugin_strict.php';
// A plugin's parameters under strict types: an int is taken for a float, nothing else is
// converted.
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
var_dump(WhpTest\kinds(1, 2, false));
var_dump(WhpTest\kinds(1, 2.5, true, 'text'));
try { WhpTest\kinds('1', 2.0, true); } catch (TypeError $e) { show($e); }
try { WhpTest\kinds(1, '2', true); } catch (TypeError $e) { show($e); }
try { WhpTest\kinds(1, 2.0, 1); } catch (TypeError $e) { show($e); }
try { WhpTest\kinds(1, 2.0, true, 5); } catch (TypeError $e) { show($e); }
try { WhpTest\greet(5); } catch (TypeError $e) { show($e); }
try { WhpTest\greet(null); } catch (TypeError $e) { show($e); }
$c = new WhpTest\Counter(1);
try { $c->add('2'); } catch (TypeError $e) { show($e); }
try { new WhpTest\Counter('3'); } catch (TypeError $e) { show($e); }
echo $c->add(2), "\n";
echo WhpTest\nap(1), "\n";
