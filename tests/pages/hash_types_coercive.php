<?php
// The hash, json and password functions' arguments outside strict types: taken into their types
// as PHP takes them, an object with __toString as its string.
class Text {
    public function __construct(private string $s) {}
    public function __toString(): string {
        echo "(", $this->s, ")";
        return $this->s;
    }
}
echo hash('md5', 1), ' ', md5(1.5), ' ', sha1('a', 1), ' ', crc32(true), ' ', hash('sha1', false), "\n";
echo hash_hmac('md5', 'a', 5), ' ', hash_pbkdf2('md5', 'a', 's', '2', '8'), ' ', strlen(hash_hkdf('md5', 'k', '3')), "\n";
var_dump(json_decode('{"a":1}', 1), json_decode(123), json_validate(1, '5'), json_decode('[1]', false, '512'));
echo substr(password_hash('a', 1, ['cost' => 4]), 0, 7), ' ', crypt(12, 'ab'), ' ', md5(-0.0), "\n";
var_dump(password_verify(1, crypt('1', '$1$x$')));
echo hash(new Text('md5'), new Text('data')), "\n";
echo md5(new Text('m')), ' ', crc32(new Text('c')), ' ', crypt(new Text('p'), new Text('ab')), "\n";
echo hash_hmac(new Text('sha1'), new Text('d'), new Text('k')), "\n";
var_dump(json_decode(new Text('[1,{"a":2}]'), true), json_validate(new Text('{}')));
$c = hash_init(new Text('md5'), 0, new Text('unused'));
hash_update($c, new Text('piece'));
echo hash_final($c), "\n";
try {
    echo hash('md5', []), "\n";
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
try {
    echo hash_hmac('md5', 'a', new stdClass), "\n";
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
try {
    echo hash_equals(new Text('a'), 'a'), "\n";
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
try {
    echo password_hash('a', [], []), "\n";
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
try {
    hash_pbkdf2('md5', 'a', 's', 'many');
} catch (TypeError $e) {
    echo $e->getMessage(), "\n";
}
