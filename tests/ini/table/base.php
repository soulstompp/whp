<?php
// The base's settings by extension: ini_get_all('core') lists every extension's, so Core's own
// are those no other loaded extension lists.
function base_settings() {
    $owned = [];
    foreach (get_loaded_extensions() as $e) {
        if ($e === 'Core') {
            continue;
        }
        $r = @ini_get_all(strtolower($e), true);
        foreach ($r === false ? [] : $r as $k => $d) {
            $owned[$k] = [$e, $d];
        }
    }
    $base = [];
    foreach (ini_get_all('core', true) as $k => $d) {
        if (!isset($owned[$k])) {
            $base[] = ['Core', $k, $d];
        }
    }
    foreach (['date', 'pcre', 'standard', 'Zend OPcache'] as $e) {
        foreach ($owned as $k => [$owner, $d]) {
            if ($owner === $e) {
                $base[] = [$e, $k, $d];
            }
        }
    }
    return $base;
}
