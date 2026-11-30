<?php
// password_hash(), password_verify(), password_get_info(), password_needs_rehash() and
// password_algos(); a salt drawn at random is checked by its shape, never by its value.
var_dump(password_algos(), PASSWORD_DEFAULT, PASSWORD_BCRYPT, PASSWORD_ARGON2I, PASSWORD_ARGON2ID,
    PASSWORD_BCRYPT_DEFAULT_COST, PASSWORD_ARGON2_DEFAULT_MEMORY_COST,
    PASSWORD_ARGON2_DEFAULT_TIME_COST, PASSWORD_ARGON2_DEFAULT_THREADS, PASSWORD_ARGON2_PROVIDER);
function shape($h) {
    $alphabet = './ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+';
    $odd = '';
    for ($i = 0; $i < strlen($h); $i++) {
        if (!str_contains($alphabet . '$=,', $h[$i])) {
            $odd .= $h[$i];
        }
    }
    return strlen($h) . ' ' . ($odd === '' ? 'clean' : 'odd');
}
$passwords = ['', 'secret', "with\x80bytes", str_repeat('long', 20)];
foreach ($passwords as $pw) {
    $h = password_hash($pw, PASSWORD_BCRYPT, ['cost' => 4]);
    echo substr($h, 0, 7), ' ', shape($h), ' ';
    var_dump(password_verify($pw, $h), password_verify($pw . 'x', $h), password_needs_rehash($h, PASSWORD_BCRYPT, ['cost' => 4]), password_needs_rehash($h, PASSWORD_BCRYPT));
    print_r(password_get_info($h));
    foreach ([PASSWORD_ARGON2I, PASSWORD_ARGON2ID] as $algo) {
        $a = password_hash($pw, $algo, ['memory_cost' => 64, 'time_cost' => 1, 'threads' => 1]);
        echo implode('$', array_slice(explode('$', $a), 0, 4)), ' ', shape($a), ' ';
        var_dump(password_verify($pw, $a), password_verify('wrong', $a),
            password_needs_rehash($a, $algo, ['memory_cost' => 64, 'time_cost' => 1, 'threads' => 1]),
            password_needs_rehash($a, $algo), password_needs_rehash($a, PASSWORD_BCRYPT));
        print_r(password_get_info($a));
    }
}
$h = password_hash('default', PASSWORD_DEFAULT, ['cost' => 5]);
echo substr($h, 0, 7), ' ', shape($h), "\n";
echo substr(password_hash('null algo', null, ['cost' => 4]), 0, 7), ' ', substr(password_hash('int', 0, ['cost' => 4]), 0, 7), ' ',
    substr(password_hash('two', '2y', ['cost' => 4]), 0, 7), ' ', substr(password_hash('true', true, ['cost' => 4]), 0, 7), "\n";
foreach ([5, '6abc', ' 7', '1e1', '04'] as $cost) {
    echo substr(password_hash('c', PASSWORD_BCRYPT, ['cost' => $cost]), 0, 7), "\n";
}
// Hashes made elsewhere, and the crypt() forms password_verify() reads.
$known = [
    '$2y$10$.vGA1O9wmRjrwAVXD98HNOgsNpDczlqm3Jq7KnEd1rVAGv3Fykk1a',
    '$2a$07$usesomesillystringfore2uDLvp1Ii2e./U9C8sBjqp8I90dH6hi',
    '$1$rasmusle$rISCgZzpwk3UhDidwXvin0',
    '$5$rounds=5000$usesomesillystri$KqJWpanXZHKq2BOB43TSaYhEWsQ1Lr5QNyPCDH/Tp.6',
    '$6$rounds=5000$usesomesillystri$D4IrlXatmP7rx3P3InaxBeoomnAihCKRVQP22JZ6EY47Wc6BkroIuUUBOov1i.S5KPgErtP/EN5mcO.ChWQW21',
    'rl.3StKT.4T8M',
    '_J9..rasmBYk8r9AiWNc',
    'not a hash',
    '',
];
foreach ($known as $k) {
    var_dump(password_verify('rasmuslerdorf', $k), password_verify('other', $k));
    print_r(password_get_info($k));
    var_dump(password_needs_rehash($k, PASSWORD_DEFAULT), password_needs_rehash($k, 'nope'), password_needs_rehash($k, 99));
}
// What PHP throws.
$cases = [['a', 'nope', []], ['a', 7, []], ['a', '', []], ['a', '0', []], ['a', PASSWORD_BCRYPT, ['cost' => 3]],
    ['a', PASSWORD_BCRYPT, ['cost' => 32]], ['a', PASSWORD_BCRYPT, ['cost' => 'abc']], ["a\0b", PASSWORD_BCRYPT, []],
    ['a', PASSWORD_ARGON2I, ['memory_cost' => 4]], ['a', PASSWORD_ARGON2ID, ['time_cost' => 0]],
    ['a', PASSWORD_ARGON2ID, ['threads' => 0]], ['a', PASSWORD_ARGON2ID, ['memory_cost' => 8, 'threads' => 2]]];
foreach ($cases as [$pw, $algo, $options]) {
    try {
        echo password_hash($pw, $algo, $options), "\n";
    } catch (ValueError $e) {
        echo get_class($e), ': ', $e->getMessage(), "\n";
    }
}
