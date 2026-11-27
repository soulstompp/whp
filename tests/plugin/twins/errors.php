<?php require __DIR__ . '/plugin.php';
// What a plugin's function throws, and what PHP throws for its arguments, outside strict types.
function show(Throwable $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { WhpTest\greet(); } catch (Throwable $e) { show($e); }
try { WhpTest\greet('a', 1, 2); } catch (Throwable $e) { show($e); }
try { WhpTest\greet([]); } catch (Throwable $e) { show($e); }
try { WhpTest\greet('a', 'many'); } catch (Throwable $e) { show($e); }
try { WhpTest\greet('a', 0); } catch (Throwable $e) { show($e); }
try { WhpTest\kinds(1, 2, 3, []); } catch (Throwable $e) { show($e); }
try { WhpTest\kinds(1, 2); } catch (Throwable $e) { show($e); }
try { WhpTest\tally('x'); } catch (Throwable $e) { show($e); }
try { WhpTest\tally([1.5]); } catch (Throwable $e) { show($e); }
try { WhpTest\live(1); } catch (Throwable $e) { show($e); }
try {
    WhpTest\fail('boom');
} catch (RuntimeException $e) {
    show($e);
    echo $e->getCode(), "\n";
}
try { new WhpTest\Counter(1, 2); } catch (Throwable $e) { show($e); }
try { new WhpTest\Counter([]); } catch (Throwable $e) { show($e); }
$c = new WhpTest\Counter(4);
try { $c->add('x'); } catch (Throwable $e) { show($e); }
try { $c->value(1); } catch (Throwable $e) { show($e); }
echo $c->add('6'), "\n";
echo WhpTest\live(), "\n";
echo "end\n";
