<?php
declare(strict_types=1);
// The preg_* functions under strict types: a number or a bool where a string or an int is wanted
// is a TypeError; the elements of an array are still read as strings.
function thrown($e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
try { preg_match('/1/', 1); } catch (TypeError $e) { thrown($e); }
try { preg_match(1, 'a'); } catch (TypeError $e) { thrown($e); }
try { preg_match('/a/', 'a', $m, '256'); } catch (TypeError $e) { thrown($e); }
try { preg_match('/a/', 'a', $m, 0, 1.0); } catch (TypeError $e) { thrown($e); }
try { preg_match_all('/a/', 'a', $m, true); } catch (TypeError $e) { thrown($e); }
try { preg_replace('/a/', 1, 'a'); } catch (TypeError $e) { thrown($e); }
try { preg_replace('/a/', 'x', 12); } catch (TypeError $e) { thrown($e); }
try { preg_replace('/a/', 'x', 'a', '1'); } catch (TypeError $e) { thrown($e); }
try { preg_filter('/a/', 'x', 1.5); } catch (TypeError $e) { thrown($e); }
try { preg_split('/a/', 'bab', '1'); } catch (TypeError $e) { thrown($e); }
try { preg_quote(1); } catch (TypeError $e) { thrown($e); }
try { preg_grep('/a/', ['a'], '1'); } catch (TypeError $e) { thrown($e); }
class Text {
    function __toString(): string {
        return 'abc';
    }
}
try { preg_match('/b/', new Text()); } catch (TypeError $e) { thrown($e); }
try { preg_replace('/b/', 'x', new Text()); } catch (TypeError $e) { thrown($e); }
try { preg_split('/b/', new Text()); } catch (TypeError $e) { thrown($e); }
echo json_encode(preg_replace(['/1/', '/2/'], ['x', 3], [12, 2.5, true])), "\n";
echo json_encode(preg_grep('/1/', [1, 2, 10, 1.5])), "\n";
echo json_encode(preg_quote('a.b', null)), "\n";
var_dump(preg_match('/(\d+)/', 'n42', $m), $m);
