<?php
declare(strict_types=1);
// The hash, json and password functions' arguments under strict types: only their own types.
$calls = 0;
try { echo hash('md5', 1), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo md5(1.5), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo sha1('a', 1), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo crc32(true), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo hash_hmac('md5', 'a', 5), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo hash_pbkdf2('md5', 'a', 's', '2'), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo hash_hkdf('md5', 'k', 1.0), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { hash_init('md5', '1'); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(json_decode('1', 1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(json_decode(1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(json_validate('1', '5')); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo password_hash('a', 1.0), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo password_hash('a', [], ['cost' => 4]), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(password_verify(1, 'x')); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { echo crypt('a', 12), "\n"; } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { var_dump(hash_equals('a', 'a'), hash_equals('a', 1)); } catch (TypeError $e) { echo $e->getMessage(), "\n"; }
try { hash('md5'); } catch (ArgumentCountError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
try { hash_algos(1); } catch (ArgumentCountError $e) { echo get_class($e), ': ', $e->getMessage(), "\n"; }
echo hash('md5', 'a', binary: false), ' ', strlen(hash(data: 'a', algo: 'sha1')), ' ', json_encode(json_decode(json: '{"a":1}', associative: true)), "\n";
