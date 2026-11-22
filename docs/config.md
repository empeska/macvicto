# Konfiguracja programu
## Moduły
- Ustawienia programu
- Zczytywanie plików konfiguracyjnych
- Zczytywanie environment
- Zczytywanie argumentów

## Opis

Konfiguracja programu będzie ładowana następująco:
Plik config, zmienne środowiska, podane argumenty

Najpierw powinno spróbować znaleźć plik konfiguracyjny z XDG base directory, /etc/macvicto/macvicto.toml i inne (nwm jeszcze jakie dokładnie). Potem, żeby nadpisać te ustawienia powinien sprawdzić zmienne środowiska a potem argumenty podane.
Następnie załaduje plik konfiguracyjny do ustawień, zmienne a potem podane argumenty.

Argumentów i zmiennych środowiskowych nie będzie tak dużo jak samego toml.

jako że config będzie wyglądał tak
```toml
[app]
data_dir = "/var/lib/macvicto"
cache_dir = "/var/cache/macvicto"

[network]
host = "127.0.0.1"
port = "10000"
...

[forgejo]
host = "192.168.1.10"
port = 3000
user = "polando"
...
```
to zmienne środowiskowe będą miały forumłę `MACVICTO_SEKCJA_OPCJA` np. `MACVICTO_NETWORK_HOST`

Sam config będzie zdeserializowanym wartością toml, który nie przewiduje nieokreślonych pól. Jezeli takie wystąpi, należy wysłać błąd do dziennika.
Ta wartość toml będzie najpierw utworzony z wartosci domyslnych, nastepnie bedzie nadpisany przez zmienne srodowiskowe, potem CLI a ostatecznie przez plik konfiguracyjny TOML

## Etapy utworzenia configu
1. Znalezienie pliku configuracyjnego
 - Z wartosci domyslnych
 - Env. Vars
 - Domyslna lokacja
2. Wczytanie domyślnego configu do toml::Value
3. Proba odczytu pliku konfiguracyjnego do toml::Value
4. Nadpisanie toml::Value przez envvars
5. Nadpisanie toml::Value przez CLI
6. Deserializacja toml::Value
7. Konfig utworzony, walidacja
