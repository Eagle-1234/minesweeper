# Minesweeper in Rust

Een klassieke Minesweeper-game die volledig in de terminal draait. Ik heb dit project geschreven in Rust om de taal beter te leren kennen — van ownership en borrowing tot het implementeren van recursieve algoritmes.

## Gebruik van AI

Ik heb tijdens dit project minimaal gebruikgemaakt van AI als hulpmiddel.

De kernlogica voor het bord, het plaatsen van de mijnen en de opzet van het spel heb ik zelf uitgedacht en opgebouwd.

## Functies

* **Aanpasbare bordgrootte:** kies bij het starten voor een vierkant bord (1 getal, bijv. `10`) of een rechthoekig bord (2 getallen, bijv. `10 50`), met zelf gekozen aantal mijnen.
* **Veilige eerste zet:** de mijnen worden pas na je eerste zet geplaatst (en als er ruimte is, blijven ook de 8 omliggende vakjes vrij).
* **Recursieve flood-fill:** Wanneer je een leeg vakje opent, klapt het hele aangrenzende veilige gebied automatisch open tot aan de randcijfers.
* **Vlaggen plaatsen:** Markeer verdachte vakjes met een `F` zodat je ze niet per ongeluk opent.
* **Kleurrijke terminal-interface:** Overzichtelijk bord met box-drawing karakters en ANSI-kleuren per cijfer.
* **Win- & verliesdetectie:** Het bord wordt volledig onthuld zodra je wint of op een mijn stapt.

## Zelf compileren en spelen

### Vereisten
* [Rust & Cargo](https://www.rust-lang.org/tools/install) geïnstalleerd op je laptop.

### Stappen
1. Clone of download deze repository en open de map in je terminal (bijvoorbeeld PowerShell of bash):
   ```bash
   cd minesweeper
   ```
2. Compileer en start het spel met Cargo:
   ```bash
   cargo run
   ```
   *(Voor een snellere, geoptimaliseerde build kun je `cargo run --release` gebruiken.)*

## Hoe het spel werkt

Elke beurt geef je coördinaten in het formaat `rij kolom` (waarbij zowel `x` als `y` lopen van `0` t/m `9`):

* **Een vakje openen:** typ `x y` (bijvoorbeeld `4 2`).
* **Een vlag plaatsen of verwijderen:** typ `f x y` (bijvoorbeeld `f 4 2`).

### Symbolen
| Symbool | Betekenis |
| :--- | :--- |
| `·` | Dicht (nog niet geopend) vakje |
| *(leeg)* | Geopend veilig vakje zonder omliggende mijnen |
| `1` – `8` | Aantal mijnen in de 8 omliggende vakjes |
| `F` | Geplaatste vlag |
| `*` | Mijn (alleen zichtbaar bij Game Over of winst) |

Het spel is gewonnen zodra alle veilige vakjes (alles behalve de mijnen) zijn geopend.