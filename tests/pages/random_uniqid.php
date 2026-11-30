<?php
// uniqid() called many times in a row: every answer differs, with more entropy or without, each
// checked by its shape only.
function shaped($u, $prefix, $entropy)
{
    if (!str_starts_with($u, $prefix)) {
        return false;
    }
    $rest = substr($u, strlen($prefix));
    $hex = 0;
    while ($hex < strlen($rest) && str_contains('0123456789abcdef', $rest[$hex])) {
        $hex++;
    }
    if (!$entropy) {
        return strlen($rest) === 13 && $hex === 13;
    }
    return strlen($rest) === 23 && $hex >= 13 && $rest[14] === '.' && is_numeric(substr($rest, 13));
}
foreach ([['', false], ['p_', false], ['', true], ['id.', true]] as [$prefix, $entropy]) {
    $seen = [];
    $shaped = 0;
    $before = '';
    $rising = 0;
    for ($i = 0; $i < 150; $i++) {
        $u = uniqid($prefix, $entropy);
        $seen[$u] = true;
        if (shaped($u, $prefix, $entropy)) {
            $shaped++;
        }
        $time = substr($u, strlen($prefix), 13);
        if ($time > $before) {
            $rising++;
        }
        $before = $time;
    }
    echo var_export($prefix, true), " ", var_export($entropy, true), ": ", count($seen), " different, ", $shaped, " shaped, ", $rising, " later than the one before\n";
}
var_dump(uniqid() !== uniqid(), uniqid('', true) !== uniqid('', true));
$apart = 0;
for ($i = 0; $i < 20; $i++) {
    if (uniqid() !== uniqid() && substr(uniqid('', true), 0, 13) !== substr(uniqid('', true), 0, 13)) {
        $apart++;
    }
}
echo $apart, " of 20 pairs called back to back differ\n";
