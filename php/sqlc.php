<?php
// SPDX-License-Identifier: MIT OR Apache-2.0
// Copyright (C) 2026 Kenneth Allen Flegal and DappleAI
//
// Whp\Sqlc\prepare() written in plain PHP, for PHP's own binary; under whp it is built in, and a
// page requires this file only where it is not. It reads the statements sql-composer composed,
// in the directories given to Whp\Sqlc\Twin\composed_in(), each with its manifest.json, so it
// prepares a template only for the counts of values those files were composed with. Each
// statement's placeholders are written as PDO's named ones, so PDO binds them on any driver.
namespace Whp\Sqlc\Twin;

/** The dialect sql-composer composes for, by the name of PDO's driver. */
const DIALECTS = ['pgsql' => 'postgres', 'sqlite' => 'sqlite', 'mysql' => 'mysql'];

/** The directories of composed files given so far, or, given $dirs, those from now on. */
function dirs(?array $dirs = null): array
{
    static $kept = [];
    if ($dirs !== null) {
        $kept = $dirs;
    }
    return $kept;
}

/** Whp\Sqlc\prepare() reads the statements composed in each of $dirs. */
function composed_in(string ...$dirs): void
{
    dirs(array_values($dirs));
}

/** Every directory of composed files given, each with its manifest. */
function composed(): array
{
    static $all = null;
    if ($all === null) {
        $all = [];
        foreach (dirs() as $dir) {
            $manifest = json_decode(file_get_contents($dir . '/manifest.json'), true, 512, JSON_THROW_ON_ERROR);
            $all[] = [$dir, $manifest];
        }
    }
    return $all;
}

/** Whp\Sqlc\prepare()'s message for argument $n, named $param. */
function value_error(int $n, string $param, string $message): \ValueError
{
    return new \ValueError("Whp\\Sqlc\\prepare(): Argument #$n (\$$param) $message");
}

/** Whether $c may stand in a name. */
function word(string $c): bool
{
    return $c !== '' && (ctype_alnum($c) || $c === '_' || ord($c) >= 0x80);
}

/**
 * $sql, composed for $dialect, with each of its numbered placeholders ($N, or ?N on SQLite)
 * written as PDO's :pN and each other ? doubled, so PDO reads none of the text but these: outside
 * string literals, quoted names, comments and dollar quotes, as PostgreSQL reads them.
 */
function placed(string $sql, string $dialect): string
{
    $sign = $dialect === 'sqlite' ? '?' : '$';
    $n = strlen($sql);
    $out = '';
    $i = 0;
    while ($i < $n) {
        $c = $sql[$i];
        $next = $i + 1 < $n ? $sql[$i + 1] : '';
        if ($c === "'" || $c === '"') {
            $escapes = $c === "'" && $i > 0 && ($sql[$i - 1] === 'E' || $sql[$i - 1] === 'e')
                && !($i > 1 && word($sql[$i - 2]));
            $end = $i + 1;
            while ($end < $n) {
                if ($escapes && $sql[$end] === '\\') {
                    $end += 2;
                    continue;
                }
                if ($sql[$end] === $c) {
                    if ($end + 1 < $n && $sql[$end + 1] === $c) {
                        $end += 2;
                        continue;
                    }
                    break;
                }
                $end++;
            }
            $out .= substr($sql, $i, $end + 1 - $i);
            $i = $end + 1;
            continue;
        }
        if ($c === '-' && $next === '-') {
            $end = strpos($sql, "\n", $i);
            $end = $end === false ? $n : $end;
            $out .= substr($sql, $i, $end - $i);
            $i = $end;
            continue;
        }
        if ($c === '/' && $next === '*') {
            $depth = 0;
            $end = $i;
            while ($end < $n) {
                if (substr($sql, $end, 2) === '/*') {
                    $depth++;
                    $end += 2;
                } elseif (substr($sql, $end, 2) === '*/') {
                    $depth--;
                    $end += 2;
                    if ($depth === 0) {
                        break;
                    }
                } else {
                    $end++;
                }
            }
            $out .= substr($sql, $i, $end - $i);
            $i = $end;
            continue;
        }
        if ($c === $sign && ctype_digit($next)) {
            $end = $i + 1;
            while ($end < $n && ctype_digit($sql[$end])) {
                $end++;
            }
            $out .= ':p' . substr($sql, $i + 1, $end - $i - 1);
            $i = $end;
            continue;
        }
        if ($c === '$' && $sign === '$' && !($i > 0 && word($sql[$i - 1]))) {
            $end = $i + 1;
            while ($end < $n && word($sql[$end]) && !($end === $i + 1 && ctype_digit($sql[$end]))) {
                $end++;
            }
            if ($end < $n && $sql[$end] === '$') {
                $tag = substr($sql, $i, $end + 1 - $i);
                $close = strpos($sql, $tag, $end + 1);
                $close = $close === false ? $n : $close + strlen($tag);
                $out .= substr($sql, $i, $close - $i);
                $i = $close;
                continue;
            }
        }
        $out .= $c === '?' ? '??' : $c;
        $i++;
    }
    return $out;
}

/** The statement in the file at $path, prepared on $pdo, each of $params bound from $values. */
function prepared(\PDO $pdo, string $path, array $params, array $values, string $dialect): \PDOStatement
{
    $statement = $pdo->prepare(placed(file_get_contents($path), $dialect));
    $used = [];
    foreach ($params as $place => $name) {
        $nth = $used[$name] ?? 0;
        $used[$name] = $nth + 1;
        $given = $values[$name];
        $value = is_array($given) ? $given[$nth % count($given)] : $given;
        $type = match (true) {
            $value === null => \PDO::PARAM_NULL,
            is_bool($value) => \PDO::PARAM_BOOL,
            is_int($value) => \PDO::PARAM_INT,
            default => \PDO::PARAM_STR,
        };
        $statement->bindValue(':p' . ($place + 1), $value, $type);
    }
    return $statement;
}

namespace Whp\Sqlc;

/**
 * The statement of $template, a path under sql-composer's template directory, composed for the
 * driver of $pdo and for as many values as $values gives each name, prepared on $pdo, each value
 * bound in every place the statement gives its name: a list's values in order, one place each.
 */
function prepare(\PDO $pdo, string $template, array $values = []): \PDOStatement
{
    $driver = $pdo->getAttribute(\PDO::ATTR_DRIVER_NAME);
    $dialect = Twin\DIALECTS[$driver] ?? $driver;
    $file = str_ends_with($template, '.sqlc') ? substr($template, 0, -5) . '.sql' : null;
    $kept = [];
    foreach (Twin\composed() as [$dir, $manifest]) {
        if ($file !== null && $manifest['dialect'] === $dialect && isset($manifest['files'][$file])) {
            $kept[] = [$dir, $manifest['files'][$file]['bind_params']];
        }
    }
    if ($kept === []) {
        throw Twin\value_error(2, 'template', "must name a template composed at the start, and $template is none");
    }
    $names = array_values(array_unique(array_merge(...array_column($kept, 1))));
    foreach ($values as $name => $value) {
        if (!is_string($name)) {
            throw Twin\value_error(3, 'values', 'must give each value by its name');
        }
        if (!in_array($name, $names, true)) {
            throw Twin\value_error(3, 'values', "gives a value for $name, which $template does not bind");
        }
        if (is_array($value) && !array_is_list($value)) {
            throw Twin\value_error(3, 'values', "gives $name an array that is not a list");
        }
    }
    foreach ($names as $name) {
        if (!array_key_exists($name, $values)) {
            throw Twin\value_error(3, 'values', "gives no value for $name, which $template binds");
        }
    }
    foreach ($kept as [$dir, $params]) {
        $fits = true;
        foreach (array_count_values($params) as $name => $n) {
            $given = is_array($values[$name]) ? count($values[$name]) : 1;
            if ($given !== $n) {
                $fits = false;
                break;
            }
        }
        if ($fits) {
            return Twin\prepared($pdo, $dir . '/' . $file, $params, $values, $dialect);
        }
    }
    throw Twin\value_error(3, 'values', "gives a count of values no statement of $template was composed for");
}
