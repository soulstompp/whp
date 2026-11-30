<?php
// The incremental hashes: hash_init(), hash_update(), hash_final() and hash_copy(), and the
// HashContext they hold.
$text = str_repeat('incremental input, ', 20);
foreach (hash_algos() as $a) {
    if (str_starts_with($a, 'snefru')) {
        continue;
    }
    $c = hash_init($a);
    for ($i = 0; $i < strlen($text); $i += 7) {
        hash_update($c, substr($text, $i, 7));
    }
    $whole = hash($a, $text);
    echo $a, ' ', hash_final($c) === $whole ? 'same' : 'differs', "\n";
}
$c = hash_init('sha256');
var_dump(hash_update($c, 'abc'));
$d = hash_copy($c);
$e = clone $c;
hash_update($d, 'def');
echo hash_final($c), "\n", hash_final($d), "\n", hash_final($e, true) === hash('sha256', 'abc', true) ? "raw\n" : "no\n";
$h = hash_init('sha1', HASH_HMAC, 'secret');
hash_update($h, 'message');
$h2 = hash_copy($h);
echo hash_final($h), ' ', hash_hmac('sha1', 'message', 'secret'), ' ', hash_final($h2), "\n";
$m = hash_init('xxh64', 0, '', ['seed' => 42]);
hash_update($m, 'seeded');
echo hash_final($m), ' ', hash('xxh64', 'seeded', false, ['seed' => 42]), "\n";
$k = hash_init('md5', 0, 'a key that is not read');
echo hash_final($k), "\n";
$x = hash_init('crc32b', 2);
echo hash_final($x), "\n";
// What it shows.
$c = hash_init('MD5');
var_dump($c);
print_r($c);
echo "\n";
var_export($c);
echo "\n";
var_dump((array)$c, get_object_vars($c), get_class($c), $c instanceof HashContext);
var_dump($c == hash_init('sha1'), $c === $c);
print_r(get_class_methods($c));
echo json_encode($c), "\n";
// What PHP throws.
hash_final($c);
foreach (['hash_update', 'hash_final', 'hash_copy'] as $f) {
    try {
        if ($f === 'hash_update') {
            hash_update($c, 'more');
        } elseif ($f === 'hash_final') {
            hash_final($c);
        } else {
            hash_copy($c);
        }
    } catch (TypeError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
try {
    $copy = clone $c;
} catch (ValueError $e) {
    echo get_class($e), ': ', $e->getMessage(), ' ', $e->getLine(), "\n";
}
try {
    $n = new HashContext();
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
foreach ([['nope', 0, ''], ['crc32', HASH_HMAC, 'k'], ['sha256', HASH_HMAC, ''], ['nope', HASH_HMAC, '']] as [$a, $f, $k]) {
    try {
        hash_init($a, $f, $k);
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
try {
    hash_init('xxh3', 0, '', ['secret' => 'x']);
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
try {
    hash_update('not a context', 'a');
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
try {
    hash_final(new stdClass);
} catch (TypeError $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
