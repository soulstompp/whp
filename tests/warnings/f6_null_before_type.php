<?php
// The built-ins that check their first argument themselves, once they have taken the others:
// what PHP deprecates or throws for taking those comes first. And implode()'s null separator.
foreach ([
    fn() => count($u0, $u1),
    fn() => count(1, null),
    fn() => count(1, 'x'),
    fn() => count(1, []),
    fn() => count(1, '1x'),
    fn() => count(1, 1.5),
    fn() => count(null),
    fn() => sizeof('s', null),
    fn() => method_exists(null, null),
    fn() => method_exists(5, null),
    fn() => method_exists(1, []),
    fn() => method_exists(1, 5),
    fn() => method_exists(null, 'm'),
    fn() => property_exists(5, null),
    fn() => property_exists([], new stdClass),
    fn() => class_implements([], null),
    fn() => class_implements([], []),
    fn() => class_parents(5, null),
    fn() => class_uses(5, null),
    fn() => count([1, 2], null),
    fn() => method_exists('stdClass', null),
    fn() => join(null, []),
    fn() => join(null, ['a', 'b']),
    fn() => implode(null, null),
    fn() => implode(null, 'x'),
    fn() => implode(null, 5),
    fn() => implode(null, new stdClass),
    fn() => implode(null),
] as $i => $f) {
    echo "-- $i\n";
    try { var_dump($f()); } catch (Throwable $e) { echo get_class($e), ": ", $e->getMessage(), "\n"; }
}
