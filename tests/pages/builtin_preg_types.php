<?php
// The preg_* functions' arguments outside strict types: numbers and bools taken as strings and
// ints, and the TypeErrors and ValueErrors PHP throws for the rest.
function show($label, $r) {
    echo $label, ': ', json_encode($r), "\n";
}

show('int subject', preg_match('/1/', 121, $m) . json_encode($m));
show('float subject', preg_match('/\./', 1.5));
show('bool subject', preg_match('/1/', true));
show('string flags', preg_match('/a/', 'a', $m, '256') . json_encode($m));
show('float offset', preg_match('/a/', 'ba', $m, 0, 1.0) . json_encode($m));
show('bool flags', preg_match_all('/a/', 'aa', $m, false) . json_encode($m));
show('int subject replaced', preg_replace('/1/', 'x', 121));
show('float replacement', preg_replace('/a/', 2.5, 'a'));
show('bool pattern array', preg_replace(['/a/', '/b/'], [true, false], 'ab'));
show('int split', preg_split('/1/', 21314));
show('string limit', preg_split('/,/', 'a,b,c', '2'));
show('int quote', preg_quote(3.25));
show('int delimiter', preg_quote('a1b', 1));
show('grep ints', preg_grep('/2/', [12, 23, 34]));

class Text {
    function __construct(private string $s) {}
    function __toString(): string {
        echo "[", $this->s, "]";
        return $this->s;
    }
}
show('stringable match', preg_match(new Text('/b/'), new Text('abc'), $m) . json_encode($m));
show('stringable all', preg_match_all('/b/', new Text('abcb')));
show('stringable replace', preg_replace(new Text('/b/'), new Text('x'), new Text('abc')));
show('stringable filter', preg_filter('/b/', 'x', new Text('b')));
show('stringable split', preg_split(new Text('/b/'), new Text('abc')));
show('stringable quote', preg_quote(new Text('a.b'), new Text('/')));
show('stringable grep', preg_grep(new Text('/b/'), ['abc', 'x']));

function thrown($e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
try { preg_match([], 'a'); } catch (Throwable $e) { thrown($e); }
try { preg_match('/a/', []); } catch (Throwable $e) { thrown($e); }
try { preg_match('/a/', 'a', $m, 'x'); } catch (Throwable $e) { thrown($e); }
try { preg_match('/a/', 'a', $m, 0, '1x'); } catch (Throwable $e) { thrown($e); }
try { preg_replace('/a/', 'x', new stdClass()); } catch (Throwable $e) { thrown($e); }
try { preg_replace(new stdClass(), 'x', 'a'); } catch (Throwable $e) { thrown($e); }
try { preg_split('/a/', 'a', []); } catch (Throwable $e) { thrown($e); }
try { preg_quote('a', []); } catch (Throwable $e) { thrown($e); }
try { preg_grep('/a/', 'a'); } catch (Throwable $e) { thrown($e); }
try { preg_last_error(1); } catch (Throwable $e) { thrown($e); }
try { preg_match('/a/'); } catch (Throwable $e) { thrown($e); }
try { preg_replace('/a/', 'b'); } catch (Throwable $e) { thrown($e); }
try { preg_match('/a/', 'a', $m, 0, 0, 1); } catch (Throwable $e) { thrown($e); }
try { preg_match('/a/', 'a', nope: 1); } catch (Throwable $e) { thrown($e); }
try { preg_match('/(a)/', 'a', $m, 3); } catch (Throwable $e) { echo $e->getTraceAsString(), "\n"; }
