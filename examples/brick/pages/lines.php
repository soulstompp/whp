<?php
// What the brick pages share: the catalogue, on the database sqlc_brick, searching the schema
// lego and then the one holding the extensions; and how a page writes its rows, one line a row.
require_once __DIR__ . '/../php/brick.php';

function catalogue(): Brick\Catalogue
{
    $pdo = new PDO('pgsql:host=127.0.0.1;port=28818;dbname=sqlc_brick', 'kenny');
    $pdo->exec('SET search_path = lego, extensions');
    return new Brick\Catalogue($pdo);
}

/** A value as a line writes it: null as \N, a bool as t or f, anything else as its string. */
function cell(mixed $value): string
{
    if ($value === null) {
        return '\N';
    }
    if (is_bool($value)) {
        return $value ? 't' : 'f';
    }
    return (string) $value;
}

/**
 * $rows one line a row, a tab between values: first the word class and the first row's property
 * names, then each row's class and its properties' values, in the order its class declares them.
 */
function lines(array $rows): void
{
    foreach ($rows as $at => $row) {
        $values = get_object_vars($row);
        if ($at === 0) {
            echo 'class', "\t", implode("\t", array_keys($values)), "\n";
        }
        $cells = [get_class($row)];
        foreach ($values as $value) {
            $cells[] = cell($value);
        }
        echo implode("\t", $cells), "\n";
    }
}
