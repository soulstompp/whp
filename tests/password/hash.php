<?php
// The census of password_hash: every algorithm and option over drawn passwords, PHP drawing
// each salt, and password_verify over every hash it made. The salts differ run to run, so this
// page runs once. Each line is a tag and its fields, every string in hex;
// tests/password/hash.out keeps PHP's answers, and whp/src/password/census.rs compares whp's
// with them, reading each salt back from its hash.

mt_srand(20261127);

function draw(int $n, int $lo, int $hi): string {
    $s = '';
    for ($i = 0; $i < $n; $i++) $s .= chr(mt_rand($lo, $hi));
    return $s;
}

$passwords = ['', 'a', 'password', "a\0b", "\0", "p\xc3\xa9", str_repeat('a', 71), str_repeat('a', 72), str_repeat('a', 72) . 'b',
    str_repeat('a', 71) . "\xff", str_repeat("\xc3\xa9", 50), str_repeat('z', 300)];
for ($i = 0; $i < 12; $i++) $passwords[] = draw(mt_rand(1, 100), 1, 255);

function opts(array $o): string {
    $s = [];
    foreach ($o as $k => $v) $s[] = "$k=$v";
    return $s ? implode(',', $s) : '-';
}

function one(string $p, $algo, array $o): void {
    try {
        $h = password_hash($p, $algo, $o);
        echo 'hash ', $algo, ' ', opts($o), ' ', bin2hex($p), ' ', bin2hex($h), "\n";
        foreach ([$p, $p . 'x', substr($p, 0, -1), ''] as $t) {
            echo 'verify ', bin2hex($t), ' ', bin2hex($h), ' ', password_verify($t, $h) ? 1 : 0, "\n";
        }
    } catch (ValueError $e) {
        echo 'hash ', $algo, ' ', opts($o), ' ', bin2hex($p), ' E', bin2hex($e->getMessage()), "\n";
    }
}

$bcrypt = [['cost' => 4], ['cost' => 5], ['cost' => 6]];
$argon = [['memory_cost' => 8, 'time_cost' => 1], ['memory_cost' => 8, 'time_cost' => 3], ['memory_cost' => 16, 'time_cost' => 1, 'threads' => 2],
    ['memory_cost' => 25, 'time_cost' => 2, 'threads' => 3], ['memory_cost' => 64, 'time_cost' => 1, 'threads' => 4], ['memory_cost' => 100, 'time_cost' => 2, 'threads' => 1],
    ['memory_cost' => 256, 'time_cost' => 1, 'threads' => 1]];
foreach ($passwords as $p) {
    foreach ($bcrypt as $o) one($p, PASSWORD_BCRYPT, $o);
    foreach ([PASSWORD_ARGON2I, PASSWORD_ARGON2ID] as $a) foreach ($argon as $o) one($p, $a, $o);
}
// The defaults, once each.
one('password', PASSWORD_BCRYPT, []);
one('password', PASSWORD_ARGON2I, []);
one('password', PASSWORD_ARGON2ID, []);

// The options refused, alone and together, to show which is read first.
$bad = [['cost' => 3], ['cost' => 32], ['cost' => -1], ['cost' => 0], ['cost' => PHP_INT_MAX], ['cost' => PHP_INT_MIN]];
foreach ($bad as $o) { one('x', PASSWORD_BCRYPT, $o); one("x\0", PASSWORD_BCRYPT, $o); }
one("x\0", PASSWORD_BCRYPT, ['cost' => 4]);
one("\0", PASSWORD_BCRYPT, ['cost' => 4]);
$abad = [['memory_cost' => 7, 'time_cost' => 1], ['memory_cost' => 0, 'time_cost' => 1], ['memory_cost' => -1, 'time_cost' => 1],
    ['memory_cost' => 4294967296, 'time_cost' => 1], ['memory_cost' => PHP_INT_MAX, 'time_cost' => 1], ['memory_cost' => PHP_INT_MIN, 'time_cost' => 1],
    ['memory_cost' => 8, 'time_cost' => 0], ['memory_cost' => 8, 'time_cost' => -1], ['memory_cost' => 8, 'time_cost' => 4294967296],
    ['memory_cost' => 8, 'time_cost' => 1, 'threads' => 0], ['memory_cost' => 8, 'time_cost' => 1, 'threads' => -1],
    ['memory_cost' => 8, 'time_cost' => 1, 'threads' => 16777216], ['memory_cost' => 8, 'time_cost' => 1, 'threads' => 16777215],
    ['memory_cost' => 8, 'time_cost' => 1, 'threads' => 2], ['memory_cost' => 15, 'time_cost' => 1, 'threads' => 2], ['memory_cost' => 23, 'time_cost' => 1, 'threads' => 3],
    ['memory_cost' => 7, 'time_cost' => 0], ['memory_cost' => 7, 'time_cost' => 1, 'threads' => 0], ['memory_cost' => 8, 'time_cost' => 0, 'threads' => 0],
    ['memory_cost' => 4294967295, 'time_cost' => 0], ['memory_cost' => 4294967296, 'time_cost' => 0],
    ['memory_cost' => 8, 'time_cost' => 4294967295, 'threads' => 0], ['memory_cost' => 8, 'time_cost' => 4294967296, 'threads' => 0],
    ['memory_cost' => 7, 'threads' => 0], ['time_cost' => 0], ['threads' => 0], ['threads' => 16777215], ['memory_cost' => 4294967295, 'threads' => 16777216]];
foreach ([PASSWORD_ARGON2I, PASSWORD_ARGON2ID] as $a) foreach ($abad as $o) one('x', $a, $o);

// The salts PHP draws: their characters over many draws.
$seen = ['2y' => [], 'argon2i' => []];
$lens = [];
for ($i = 0; $i < 2000; $i++) {
    $h = password_hash('x', PASSWORD_BCRYPT, ['cost' => 4]);
    foreach (str_split(substr($h, 7, 21)) as $c) $seen['2y'][$c] = 1;
    $h = password_hash('x', PASSWORD_ARGON2I, ['memory_cost' => 8, 'time_cost' => 1]);
    $parts = explode('$', $h);
    $s = base64_decode($parts[4]);
    $lens[strlen($s)] = 1;
    foreach (str_split($s) as $c) $seen['argon2i'][$c] = 1;
}
foreach (array_keys($lens) as $l) echo "saltlen argon2i $l\n";
foreach ($seen as $a => $cs) { ksort($cs); echo 'saltchars ', $a, ' ', bin2hex(implode('', array_keys($cs))), "\n"; }
echo "end\n";
