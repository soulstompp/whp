<?php
// hash(), md5(), sha1() and crc32() over every algorithm hash_algos() lists but Snefru's two.
$algos = hash_algos();
echo count($algos), ' ', count(hash_hmac_algos()), "\n";
echo implode(',', $algos), "\n";
echo implode(',', hash_hmac_algos()), "\n";
$inputs = ['', 'abc', "\x00\xff\x80\x7f binary", str_repeat('The quick brown fox ', 13)];
foreach ($algos as $a) {
    if (str_starts_with($a, 'snefru')) {
        continue;
    }
    echo $a, ':';
    foreach ($inputs as $s) {
        echo ' ', hash($a, $s);
    }
    $raw = hash($a, 'abc', true);
    echo ' ', strlen($raw), ' ', hash('md5', $raw), "\n";
}
foreach (['MD5', 'Sha256', 'CRC32B'] as $a) {
    echo $a, ' ', hash($a, 'abc'), "\n";
}
foreach ($inputs as $s) {
    echo md5($s), ' ', sha1($s), ' ', crc32($s), "\n";
    echo strlen(md5($s, true)), ' ', md5(md5($s, true)), ' ', md5(sha1($s, true)), "\n";
}
echo crc32('The quick brown fox jumped over the lazy dog.'), "\n";
echo md5(5), ' ', sha1(1.5), ' ', crc32(true), "\n";
// The seeded algorithms, and xxh3's secret.
foreach (['murmur3a', 'murmur3c', 'murmur3f', 'xxh32', 'xxh64', 'xxh3', 'xxh128'] as $a) {
    foreach ([0, 1, -1, 123456789, PHP_INT_MAX] as $seed) {
        echo $a, ' ', $seed, ' ', hash($a, 'seeded input', false, ['seed' => $seed]), "\n";
    }
    echo $a, ' none ', hash($a, 'seeded input', false, []), ' ', hash($a, 'seeded input', false, ['other' => 'x']), "\n";
}
$secret = str_repeat('a secret of at least 136 bytes ', 5);
echo hash('xxh3', 'abc', false, ['secret' => $secret]), ' ', hash('xxh128', 'abc', false, ['secret' => $secret]), "\n";
echo hash('md5', 'abc', false, ['seed' => 'ignored', 'secret' => 5]), "\n";
// What PHP throws.
foreach ([['nope', 'a'], ['', 'a'], ['md5 ', 'a']] as [$a, $s]) {
    try {
        echo hash($a, $s), "\n";
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
try {
    echo hash('xxh3', 'a', false, ['secret' => 'short']), "\n";
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
try {
    echo hash('xxh128', 'a', false, ['seed' => 1, 'secret' => $secret]), "\n";
} catch (Error $e) {
    echo get_class($e), ': ', $e->getMessage(), "\n";
}
