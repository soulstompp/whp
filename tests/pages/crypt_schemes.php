<?php
// crypt() under every scheme PHP gives, with fixed salts, and its failures.
var_dump(CRYPT_SALT_LENGTH, CRYPT_STD_DES, CRYPT_EXT_DES, CRYPT_MD5, CRYPT_BLOWFISH, CRYPT_SHA256, CRYPT_SHA512);
$passwords = ['', 'rasmuslerdorf', "nul\0cut", "\x80\xff high", str_repeat('x', 80)];
$salts = [
    'rl', 'ab', '..', 'a', '', "\x80\x81", '_J9..rasm', '_J9.', '$1$rasmusle$', '$1$', '$1$abcdefghijkl$',
    '$2y$07$usesomesillystringforsalt$', '$2a$04$abcdefghijklmnopqrstuu', '$2x$05$abcdefghijklmnopqrstuu',
    '$2b$04$abcdefghijklmnopqrstuu', '$2y$03$abcdefghijklmnopqrstuu', '$2y$04$short',
    '$5$rounds=5000$usesomesillystringforsalt$', '$5$saltstring', '$5$rounds=1000$x$',
    '$6$rounds=5000$usesomesillystringforsalt$', '$6$saltstring', '$6$rounds=999999999999$x$', '$6$rounds=10$abc',
    '*0', '*1', '$9$x', '$$',
];
foreach ($passwords as $pw) {
    foreach ($salts as $salt) {
        echo bin2hex_free($salt), ' ', crypt($pw, $salt), "\n";
    }
}
function bin2hex_free($s) {
    $out = '';
    for ($i = 0; $i < strlen($s); $i++) {
        $c = ord($s[$i]);
        $out .= $c < 32 || $c > 126 ? sprintf('\\x%02x', $c) : $s[$i];
    }
    return $out;
}
