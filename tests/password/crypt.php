<?php
// The census of crypt() and of what password_verify, password_get_info and
// password_needs_rehash read, every answer fixed by its input: run twice, the two runs agree.
// Each line is a tag and its fields, every string in hex; tests/password/crypt.out keeps
// PHP's answers, and whp/src/password/census.rs compares whp's with them.

mt_srand(20261126);

function draw(int $n, int $lo, int $hi): string {
    $s = '';
    for ($i = 0; $i < $n; $i++) $s .= chr(mt_rand($lo, $hi));
    return $s;
}

// The passwords: empty, short and long, at every length a scheme cuts at, with NUL, and
// non-ASCII, then drawn ones.
$passwords = ['', 'a', 'pw', 'password', "\0", "a\0b", "\0a", "ab\0", "p\xc3\xa9", "\xe6\x97\xa5\xe6\x9c\xac", "\xff", "\x80\x80", "\xff\xff\xff\xff"];
foreach ([7, 8, 9, 15, 16, 17, 31, 32, 33, 63, 64, 65, 71, 72, 73, 100, 200] as $n) {
    $passwords[] = substr(str_repeat('abcdefghijklmnopqrstuvwxyz0123456789', 8), 0, $n);
}
$passwords[] = str_repeat("\xc3\xa9", 40);
$passwords[] = str_repeat('a', 71) . "\xff";
$passwords[] = str_repeat('a', 72) . 'b';
for ($i = 0; $i < 24; $i++) $passwords[] = draw(mt_rand(1, 90), 1, 255);
for ($i = 0; $i < 8; $i++) $passwords[] = draw(mt_rand(1, 20), 32, 126);
$wrong = ['', 'x', 'password ', "pw\0"];

// The salts each scheme reads, and those it refuses.
$salts = [
    // standard DES
    'ab', '..', 'zz', '/.', 'Az', '9Z', 'abcdef', 'a', '', 'a!', '!a', "a\x80", "a\n", ' a', 'a$',
    // extended DES
    '_J9..rasm', '_/...abcd', '_.../abcd', '_zz..abcd', '_J9..rasmXYZ', '_J9..ras', '_J9..ras!', '_....rasm', '_!9..rasm', '_', '_J9.',
    // MD5
    '$1$', '$1$abc', '$1$abc$', '$1$abcdefgh', '$1$abcdefghijk', '$1$abcdefgh$xx', '$1$a!b$', "\$1\$a\x80", "\$1\$\xc3\xa9", '$1$$', '$1$:;', '$1$a b',
    // SHA-256 and SHA-512
    '$5$', '$5$abc', '$5$abc$', '$5$abcdefghijklmnop', '$5$abcdefghijklmnopq', '$5$abcdefghijklmnopqrstuv$x', '$5$a$b', "\$5\$\xc3\xa9\xff",
    '$5$rounds=1000$abc', '$5$rounds=1001$abc', '$5$rounds=1234$', '$5$rounds=999$abc', '$5$rounds=0$abc', '$5$rounds=$abc',
    '$5$rounds=12x$abc', '$5$rounds=-5$abc', '$5$rounds=01000$abc', '$5$rounds=+1000$abc', '$5$rounds= 1000$abc', "\$5\$rounds=\t1000\$abc",
    '$5$rounds=1000', '$5$rounds=1000x', '$5$rounds=1000000000$abc', '$5$rounds=99999999999999999999999$abc', '$5$rounds=-18446744073709550616$abc',
    '$5$rounds=1000$abcdefghijklmnopqrst', '$5$ROUNDS=1000$abc', '$5$rounds=1000$$abc', '$5$rounds=1000$rounds=2000$abc', '$5$rounds=0x10$abc',
    '$5$rounds=' . str_repeat(' ', 130) . '1000$abc',
    '$6$', '$6$abc', '$6$abcdefghijklmnopqrst', '$6$rounds=1000$abc', '$6$rounds=1002$x', '$6$rounds=999$abc', '$6$rounds=12x$abc',
    // Blowfish
    '$2a$04$abcdefghijklmnopqrstuv', '$2b$04$abcdefghijklmnopqrstuv', '$2x$04$abcdefghijklmnopqrstuv', '$2y$04$abcdefghijklmnopqrstuv',
    '$2y$05$./ABCDEFGHIJKLMNOPQRSu', '$2a$05$9876543210zyxwvutsrqpO', '$2x$04$..........................', '$2y$04$999999999999999999999u',
    '$2y$04$abcdefghijklmnopqrstu.', '$2y$04$abcdefghijklmnopqrstuO', '$2y$04$abcdefghijklmnopqrstue', '$2y$04$abcdefghijklmnopqrstuz',
    '$2y$04$abcdefghijklmnopqrstuvwxyz', '$2y$04$abcdefghijklmnopqrstuv$',
    '$2y$04$abcdefghijklmnopqrstu', '$2y$03$abcdefghijklmnopqrstuv', '$2y$32$abcdefghijklmnopqrstuv', '$2y$4$abcdefghijklmnopqrstuv',
    '$2y$04abcdefghijklmnopqrstuv', '$2c$04$abcdefghijklmnopqrstuv', '$2$04$abcdefghijklmnopqrstuv', '$2y$04$abcdefghijklmnopqrstu!',
    '$2y$04$!bcdefghijklmnopqrstuv', '$2y$+4$abcdefghijklmnopqrstuv', '$2y$0a$abcdefghijklmnopqrstuv', '$2Y$04$abcdefghijklmnopqrstuv',
    '$2y$', '$2y$04$', '$2y$04$abcdefghijklmnopqrstu' . "\0" . 'v',
    // others and failures
    '*0', '*1', '*0abc', '*', '*01', '$3$abc', '$7$abc', '$y$abc', '$argon2id$v=19$m=8,t=1,p=1$YWJjZGVmZ2g', '$', '$$', "\0ab", "ab\0",
];
// Blowfish's salts again, with passwords that tell its prefixes apart.
$bf = ['$2a$04$abcdefghijklmnopqrstuv', '$2b$04$abcdefghijklmnopqrstuv', '$2x$04$abcdefghijklmnopqrstuv', '$2y$04$abcdefghijklmnopqrstuv'];
$high = ["\x41", "\x7f", "\x80", "\xa3", "\xc3", "\xff"];
$bfpw = [];
foreach ($high as $a) {
    $bfpw[] = $a;
    foreach ($high as $b) {
        $bfpw[] = $a . $b;
        foreach ($high as $c) $bfpw[] = $a . $b . $c;
    }
}
foreach ([4, 5, 6, 7, 8, 9, 70, 71, 72] as $n) {
    foreach (["\x80", "\xff", "\xa3"] as $h) {
        $bfpw[] = str_repeat('a', $n - 1) . $h;
        $bfpw[] = $h . str_repeat('a', $n - 1);
    }
}
for ($i = 0; $i < 40; $i++) $bfpw[] = draw(mt_rand(1, 12), 128, 255);
for ($i = 0; $i < 40; $i++) $bfpw[] = draw(mt_rand(1, 80), 1, 255);

$stored = [];
foreach ($salts as $s) {
    foreach ($passwords as $p) {
        $r = crypt($p, $s);
        echo 'crypt ', bin2hex($p), ' ', bin2hex($s), ' ', bin2hex($r), "\n";
        if (strlen($r) > 2 && !isset($stored[$r])) $stored[$r] = $p;
    }
}
foreach ($bf as $s) {
    foreach ($bfpw as $p) echo 'crypt ', bin2hex($p), ' ', bin2hex($s), ' ', bin2hex(crypt($p, $s)), "\n";
}

// password_verify over every stored form, the right password and wrong ones, and each form
// cut and changed.
$n = 0;
foreach ($stored as $h => $p) {
    if ($n++ % 3 != 0) continue;
    $h = (string) $h;
    $tries = [$p, $p . 'x'];
    foreach ($wrong as $w) $tries[] = $w;
    foreach ($tries as $t) echo 'verify ', bin2hex($t), ' ', bin2hex($h), ' ', password_verify($t, $h) ? 1 : 0, "\n";
    foreach ([substr($h, 0, -1), $h . 'x', $h . "\0", strtoupper($h), substr($h, 0, -1) . ($h[strlen($h) - 1] == '.' ? '/' : '.')] as $m) {
        echo 'verify ', bin2hex($p), ' ', bin2hex($m), ' ', password_verify($p, $m) ? 1 : 0, "\n";
    }
}

// The Argon2 forms whp made with version 16 and with longer hashes, and changes of PHP's.
$argon = [];
foreach (file(__DIR__ . '/argon-forms.txt', FILE_IGNORE_NEW_LINES) as $line) {
    if ($line === '' || $line[0] === '#') continue;
    [$p, $h] = explode(' ', $line);
    $argon[] = [hex2bin($p), hex2bin($h)];
}
foreach ($argon as [$p, $h]) {
    foreach ([$p, $p . 'x', ''] as $t) echo 'verify ', bin2hex($t), ' ', bin2hex($h), ' ', password_verify($t, $h) ? 1 : 0, "\n";
    $parts = explode('$', $h);
    $last = count($parts) - 1;
    $changed = [
        str_replace('$v=19$', '$', $h), str_replace('v=19', 'v=16', $h), str_replace('v=16', 'v=19', $h),
        str_replace('v=19', 'v=18', $h), str_replace('v=19', 'v=019', $h), str_replace('v=19', 'v=+19', $h),
        str_replace('v=19', 'v= 19', $h), str_replace('v=19', 'v=', $h), str_replace('m=', 'm=0', $h),
        str_replace(',t=', ',t=0', $h), str_replace(',p=', ',p=0', $h), str_replace('m=', 'm=+', $h),
        str_replace('m=', 'm= ', $h), str_replace(',t=', ',t=1', $h), str_replace(',p=', ',p=1', $h),
        str_replace(',t=', ', t=', $h), str_replace('m=', 'm=4294967304', $h), str_replace(',p=', ',p=16777216', $h),
        str_replace('$argon2id$', '$argon2i$', $h), str_replace('$argon2i$', '$argon2id$', $h),
        str_replace('$argon2', '$argon2d', $h), $h . '$', $h . '=', $h . '==', $h . "\0",
        substr($h, 0, -1), substr($h, 0, -2), substr($h, 0, -3), ' ' . $h, $h . ' ', strtoupper($h),
        implode('$', array_merge(array_slice($parts, 0, $last - 1), [$parts[$last - 1] . '=', $parts[$last]])),
        implode('$', array_merge(array_slice($parts, 0, $last - 1), [substr($parts[$last - 1], 0, -1), $parts[$last]])),
        implode('$', array_merge(array_slice($parts, 0, $last - 1), [substr($parts[$last - 1], 0, 10), $parts[$last]])),
        implode('$', array_merge(array_slice($parts, 0, $last - 1), ['', $parts[$last]])),
        implode('$', array_merge(array_slice($parts, 0, $last), [''])),
        implode('$', array_merge(array_slice($parts, 0, $last), [substr($parts[$last], 0, 5)])),
        implode('$', array_merge(array_slice($parts, 0, $last), [substr($parts[$last], 0, 6)])),
        implode('$', array_merge(array_slice($parts, 0, $last), [substr($parts[$last], 0, 7)])),
        implode('$', array_merge(array_slice($parts, 0, $last - 1), [str_replace('+', '.', $parts[$last - 1]), str_replace('+', '.', $parts[$last])])),
        implode('$', array_merge(array_slice($parts, 0, $last - 1), [str_replace('/', '_', $parts[$last - 1]), str_replace('/', '_', $parts[$last])])),
        str_replace(',p=', ',keyid=ab,p=', $h), preg_replace('/p=(\d+)/', 'p=$1,data=YWJj', $h),
    ];
    foreach (array_unique($changed) as $m) {
        if ($m === $h) continue;
        echo 'verify ', bin2hex($p), ' ', bin2hex($m), ' ', password_verify($p, $m) ? 1 : 0, "\n";
    }
}

// password_get_info and password_needs_rehash over the forms each reads, and those it does not.
$b = '$2y$04$abcdefghijklmnopqrstuubyCG3zY1GIXMyxfivm.ClDiInHzxjiq';
$forms = [$b, '$2y$12' . substr($b, 6), '$2y$31' . substr($b, 6), '$2y$32' . substr($b, 6), '$2y$03' . substr($b, 6), '$2y$00' . substr($b, 6),
    '$2y$99' . substr($b, 6), '$2y$4$$' . substr($b, 7), '$2y$+4' . substr($b, 6), '$2y$ 4' . substr($b, 6), '$2y$4x' . substr($b, 6),
    '$2y$04x' . substr($b, 7), substr($b, 0, 20) . '!' . substr($b, 21), substr($b, 0, 59), $b . 'q', substr($b, 0, 59) . "\x80",
    '$2y$04$' . str_repeat('$', 53), '$2a$04' . substr($b, 6), '$2b$04' . substr($b, 6), '$2x$04' . substr($b, 6), '$2Y$04' . substr($b, 6),
    '$2y$0' . "\0" . substr($b, 6), '$2y$-1' . substr($b, 6), '$2y$1a' . substr($b, 6),
    '$argon2i$v=19$m=8,t=1,p=1$x', '$argon2id$v=19$m=8,t=1,p=1$x', '$argon2i$v=19$m=8,t=X,p=1$x', '$argon2i$v=19$m=8',
    '$argon2i$v=19$m=8,t=2', '$argon2i$v=19$m=08,t=01,p=01$x', '$argon2i$v=19$m=-8,t=1,p=1$x', '$argon2i$v=19$m= 8,t=1,p=1$x',
    "\$argon2i\$v=19\$m=\t8,t=1,p=1\$x", '$argon2i$v=19$m=99999999999,t=1,p=1$x', '$argon2i$v=19$m=99999999999999999999999,t=1,p=1$x',
    '$argon2i$v=19$m=-99999999999999999999999,t=1,p=1$x', '$argon2i$v=16$m=8,t=1,p=1$x', '$argon2i$v=xx$m=8,t=1,p=1$x',
    '$argon2i$v=$m=8,t=1,p=1$x', '$argon2i$v=-1$m=8,t=1,p=1$x', '$argon2i$v=99999999999999$m=8,t=1,p=1$x',
    '$argon2i$v=19$t=1,m=8,p=1$x', '$argon2i$V=19$m=8,t=1,p=1$x', '$argon2i$m=8,t=1,p=1$x', '$argon2i$v=19$m=8,t=1,p=1', '$argon2i', '$argon2i$',
    '$argon2id$', '$argon2ix$v=19$m=8,t=1,p=1$x', '$argon2d$v=19$m=8,t=1,p=1$x', '$argon2id$v=19$m=8,t=2,p=3$x',
    '$argon2i$v=19$m=8,t=2,p=3,data=x$x', '$argon2i$v=19$m=+8,t=1,p=1$x', '$argon2i$v=19$m=8,t=1,p=0$x', '$argon2i$v=19$m=4294967296,t=1,p=1$x',
    '$argon2i$v=19$m=8,t=1,p=1x$', '$argon2i$v=19$$m=8,t=1,p=1$x', '$argon2i$v=19 $m=8,t=1,p=1$x', '$argon2i$v= 19$m=8,t=1,p=1$x',
    '$argon2i$v=+19$m=8,t=1,p=1$x', '$argon2i$v=19$m=65536,t=4,p=1$x', '$argon2id$v=19$m=65536,t=4,p=1$x', '$ARGON2I$v=19$m=8,t=1,p=1$x',
    '', 'x', '*0', '$1$abc$Or2rbeUYTvt12aiVzMuS/.', 'abzlUXK5ed5rs', '$5$abc$bBHLwRRW2Li0XKaX13kz/g2fkDil4Jx46aNvd.48MS8',
];
foreach ($forms as $f) {
    $i = password_get_info($f);
    $o = [];
    foreach ($i['options'] as $k => $v) $o[] = "$k=$v";
    echo 'info ', bin2hex($f), ' ', $i['algo'] ?? '-', ' ', $i['algoName'], ' ', $o ? implode(',', $o) : '-', "\n";
}
$algos = [null, 0, 1, 2, 3, 4, -1, '2y', 'argon2i', 'argon2id', 'nope', ''];
$optsets = [[], ['cost' => 4], ['cost' => 12], ['cost' => 99], ['memory_cost' => 8, 'time_cost' => 1, 'threads' => 1],
    ['memory_cost' => 65536], ['time_cost' => 2], ['threads' => 3], ['memory_cost' => 8, 'time_cost' => 2, 'threads' => 3], ['memory_cost' => 7]];
foreach ($forms as $f) {
    foreach ($algos as $a) {
        foreach ($optsets as $o) {
            $os = [];
            foreach ($o as $k => $v) $os[] = "$k=$v";
            echo 'rehash ', bin2hex($f), ' ', $a === null ? 'null' : (is_int($a) ? "i$a" : 's' . bin2hex($a)), ' ', $os ? implode(',', $os) : '-', ' ', password_needs_rehash($f, $a, $o) ? 1 : 0, "\n";
        }
    }
}
echo "end\n";
