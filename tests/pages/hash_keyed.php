<?php
// hash_hmac() over every algorithm hash_hmac_algos() lists, hash_hkdf(), hash_pbkdf2() and
// hash_equals().
$keys = ['', 'key', str_repeat('k', 200)];
foreach (hash_hmac_algos() as $a) {
    if (str_starts_with($a, 'snefru')) {
        continue;
    }
    echo $a, ':';
    foreach ($keys as $k) {
        echo ' ', hash_hmac($a, 'The quick brown fox jumps over the lazy dog', $k);
    }
    echo ' ', md5(hash_hmac($a, 'abc', 'key', true)), "\n";
}
foreach (['crc32', 'adler32', 'fnv1a64', 'xxh3', 'joaat', 'nope'] as $a) {
    try {
        echo hash_hmac($a, 'a', 'k'), "\n";
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
// HKDF: lengths, info and salt, the digest's whole where the length is 0.
foreach (['sha256', 'sha1', 'md5', 'sha3-512', 'whirlpool'] as $a) {
    foreach ([0, 1, 16, 42, 100] as $n) {
        echo $a, ' ', $n, ' ', md5(hash_hkdf($a, 'input key', $n)), ' ',
            strlen(hash_hkdf($a, 'input key', $n, 'info')), ' ',
            md5(hash_hkdf($a, 'input key', $n, 'info', 'salt')), "\n";
    }
}
echo md5(hash_hkdf('sha256', 'k', 255 * 32)), "\n";
$cases = [['crc32', 'k', 0], ['nope', '', 0], ['sha256', '', 0], ['sha256', 'k', -1],
    ['sha256', 'k', 255 * 32 + 1], ['md5', 'k', 4081]];
foreach ($cases as [$a, $k, $n]) {
    try {
        echo hash_hkdf($a, $k, $n), "\n";
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
// PBKDF2: hexadecimal lengths count digits, binary ones bytes.
foreach (['sha256', 'sha1', 'md5', 'sha512', 'ripemd160'] as $a) {
    foreach ([1, 2, 1000] as $it) {
        foreach ([0, 5, 20, 33, 100] as $n) {
            echo $a, ' ', $it, ' ', $n, ' ', hash_pbkdf2($a, 'password', 'salt', $it, $n), ' ',
                md5(hash_pbkdf2($a, 'password', 'salt', $it, $n, true)), "\n";
        }
    }
}
echo hash_pbkdf2('sha256', '', '', 1), "\n";
$cases = [['crc32', 1, 0], ['nope', 0, -1], ['sha256', 0, 0], ['sha256', -5, 0], ['sha256', 1, -1]];
foreach ($cases as [$a, $it, $n]) {
    try {
        echo hash_pbkdf2($a, 'p', 's', $it, $n), "\n";
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
var_dump(hash_equals('abc', 'abc'), hash_equals('abc', 'abd'), hash_equals('abc', 'ab'),
    hash_equals('', ''), hash_equals("a\0b", "a\0b"));
foreach ([[1, 'a'], ['a', 1], ['a', null], [1.5, 'a'], ['a', true], [['a'], 'a']] as [$x, $y]) {
    try {
        var_dump(hash_equals($x, $y));
    } catch (TypeError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
