let game = null;
let selected = null;

async function api(path, options = {}) {
    const response = await fetch(path, options);

    if (!response.ok) {
        let details = `HTTP ${response.status}`;

        try {
            const body = await response.json();
            details = JSON.stringify(body);
        } catch {
            // La réponse n'est pas du JSON.
        }

        throw new Error(details);
    }

    return response.json();
}

async function refreshGame() {
    game = await api("/game");
    render();
}

function positionKey(position) {
    return `${position.x},${position.y}`;
}

function formatPosition(position) {
    return `(${position.x}, ${position.y})`;
}

function weaponName(weapon) {
    switch (weapon) {
        case "Knife":
            return "Couteau";

        case "Pistol":
            return "Pistolet";

        default:
            return weapon;
    }
}

function getEquippedWeapon(survivor) {
    if (!survivor.inventory) {
        return null;
    }

    return survivor.inventory.weapons[
        survivor.inventory.equipped_weapon
    ];
}

function getDoorAt(position) {
    return game.map.doors.find((door) => {
        return positionKey(door.position) === positionKey(position);
    });
}

function getZombieAt(position) {
    return game.zombies.find((zombie) => {
        return positionKey(zombie.position) === positionKey(position);
    });
}

function getSurvivorAt(position) {
    return game.survivors.find((survivor) => {
        return positionKey(survivor.position) === positionKey(position);
    });
}

function isBlocked(position) {
    return game.map.blocked.some((blockedPosition) => {
        return positionKey(blockedPosition) === positionKey(position);
    });
}

function isAdjacent(first, second) {
    const distance =
        Math.abs(first.x - second.x)
        + Math.abs(first.y - second.y);

    return distance === 1;
}

function isSelected(position) {
    if (!selected) {
        return false;
    }

    if (selected.type === "door") {
        return (
            positionKey(selected.position)
            === positionKey(position)
        );
    }

    if (selected.type === "zombie") {
        const zombie = getZombieAt(position);

        return zombie && zombie.id === selected.id;
    }

    return false;
}

function doorStateName(state) {
    if (typeof state === "string") {
        return state;
    }

    if (state.Barricaded) {
        return `Barricaded (${state.Barricaded.resistance})`;
    }

    return "Inconnu";
}

function doorDisplay(door) {
    if (door.state === "Closed") {
        return "🚪";
    }

    if (door.state === "Open") {
        return "🟩";
    }

    if (door.state === "Broken") {
        return "💥";
    }

    if (door.state.Barricaded) {
        return `🪵${door.state.Barricaded.resistance}`;
    }

    return "?";
}

function render() {
    renderMap();
    renderStatus();
    renderActions();
    renderJournal();
}

function renderMap() {
    const mapElement = document.querySelector("#map");

    mapElement.innerHTML = "";
    mapElement.style.gridTemplateColumns =
        `repeat(${game.map.width}, 52px)`;

    for (let y = 0; y < game.map.height; y += 1) {
        for (let x = 0; x < game.map.width; x += 1) {
            const position = { x, y };
            const cell = document.createElement("button");

            cell.className = "cell";

            if (isSelected(position)) {
                cell.classList.add("selected");
            }

            const blocked = isBlocked(position);
            const door = getDoorAt(position);
            const survivor = getSurvivorAt(position);
            const zombie = getZombieAt(position);

            if (blocked) {
                cell.classList.add("blocked");
                cell.textContent = "🧱";
            } else if (door) {
                const state = doorStateName(door.state);

                if (state === "Closed") {
                    cell.classList.add("door-closed");
                } else if (state === "Open") {
                    cell.classList.add("door-open");
                } else if (state === "Broken") {
                    cell.classList.add("door-broken");
                } else {
                    cell.classList.add("door-barricaded");
                }

                cell.textContent = doorDisplay(door);
                cell.title = `Porte : ${state}`;
            }

            if (survivor) {
                cell.classList.add("survivor");
                cell.textContent = "🧍";
                cell.title =
                    `${survivor.name} | PV : ${survivor.health}`;
            } else if (zombie) {
                cell.classList.add("zombie");
                cell.textContent = "🧟";
                cell.title =
                    `${zombie.zombie_type} | PV : ${zombie.health}`;
            }

            cell.addEventListener("click", () => {
                handleCellClick(position);
            });

            mapElement.appendChild(cell);
        }
    }
}

function renderStatus() {
    const statusElement = document.querySelector("#game-status");
    const survivor = game.survivors[0];
    const inventory = survivor.inventory;
    const equippedWeapon = getEquippedWeapon(survivor);

    const weaponOptions = inventory.weapons
        .map((weapon, index) => {
            const selectedAttribute =
                index === inventory.equipped_weapon
                    ? "selected"
                    : "";

            return `
                <option value="${weapon}" ${selectedAttribute}>
                    ${weaponName(weapon)}
                </option>
            `;
        })
        .join("");

    statusElement.innerHTML = `
        <p>
            <strong>Tour :</strong>
            <span>${game.turn}</span>
        </p>

        <p>
            <strong>Menace :</strong>
            <span>${game.threat_level}</span>
        </p>

        <p>
            <strong>Survivant :</strong>
            <span>${survivor.name}</span>
        </p>

        <p>
            <strong>Points d'action :</strong>
            <span>${survivor.action_points}</span>
        </p>

        <p>
            <strong>Vie :</strong>
            <span>${survivor.health}</span>
        </p>

        <p>
            <strong>Arme équipée :</strong>
            <span>${weaponName(equippedWeapon)}</span>
        </p>

        <p>
            <strong>Inventaire :</strong>
        </p>

        <ul class="inventory-list">
            ${inventory.weapons
                .map((weapon) => {
                    return `<li>${weaponName(weapon)}</li>`;
                })
                .join("")}
        </ul>

        <label for="weapon-select">
            Équiper une arme :
        </label>

        <select id="weapon-select">
            ${weaponOptions}
        </select>

        <button id="equip-button">
            Équiper
        </button>
    `;

    document
        .querySelector("#equip-button")
        .addEventListener("click", async () => {
            const weapon = document.querySelector(
                "#weapon-select"
            ).value;

            try {
                await executeAction("/game/actions/equip", {
                    survivor_id: survivor.id,
                    weapon,
                });
            } catch (error) {
                writeLog(`Erreur d'équipement : ${error.message}`);
            }
        });
}

function renderActions() {
    const survivor = game.survivors[0];
    const equippedWeapon = getEquippedWeapon(survivor);

    const buttons = {
        enter: document.querySelector("#enter-door-button"),
        open: document.querySelector("#open-door-button"),
        close: document.querySelector("#close-door-button"),
        barricade: document.querySelector("#barricade-door-button"),
        attack: document.querySelector("#attack-button"),
        shoot: document.querySelector("#shoot-button"),
    };

    Object.values(buttons).forEach((button) => {
        if (button) {
            button.hidden = true;
        }
    });

    if (!selected) {
        return;
    }

    if (selected.type === "door") {
        const door = getDoorAt(selected.position);

        if (!door) {
            return;
        }

        const doorIsTraversable =
            door.state === "Open"
            || door.state === "Broken";

        if (
            doorIsTraversable
            && isAdjacent(
                survivor.position,
                selected.position
            )
        ) {
            buttons.enter.hidden = false;
        }

        buttons.open.hidden = false;
        buttons.close.hidden = false;
        buttons.barricade.hidden = false;
    }

    if (selected.type === "zombie") {
        if (equippedWeapon === "Knife") {
            buttons.attack.hidden = false;
        }

        if (equippedWeapon === "Pistol") {
            buttons.shoot.hidden = false;
        }
    }
}

function renderJournal() {
    const journal = document.querySelector("#log");

    if (!game.events || game.events.length === 0) {
        journal.textContent = "Aucun événement pour le moment.";
        return;
    }

    journal.textContent = game.events
        .map((event, index) => {
            return `${index + 1}. ${eventMessage(event)}`;
        })
        .join("\n");
}

function eventMessage(event) {
    const data = event.data || {};

    switch (event.type) {
        case "SurvivorMoved":
            return `Le survivant ${data.survivor_id} se déplace de `
                + `${formatPosition(data.from)} vers `
                + `${formatPosition(data.to)}.`;

        case "WeaponEquipped":
            return `Le survivant ${data.survivor_id} équipe `
                + `${weaponName(data.weapon)}.`;

        case "DoorOpened":
            return `La porte en ${formatPosition(data.position)} `
                + "est ouverte.";

        case "DoorClosed":
            return `La porte en ${formatPosition(data.position)} `
                + "est fermée.";

        case "DoorBarricaded":
            return `La porte en ${formatPosition(data.position)} `
                + `est barricadée avec ${data.resistance} `
                + "points de résistance.";

        case "NoiseCreated":
            return `Un bruit d'intensité ${data.intensity} est créé `
                + `en ${formatPosition(data.position)}.`;

        case "SurvivorAttacked":
            return `Le survivant ${data.survivor_id} attaque le zombie `
                + `${data.zombie_id} avec un `
                + `${weaponName(data.weapon)} et inflige `
                + `${data.damage} dégât(s).`;

        case "ShotFired":
            return `Le survivant ${data.survivor_id} tire avec un `
                + `${weaponName(data.weapon)} sur le zombie `
                + `${data.zombie_id}.`;

        case "ZombieDamaged":
            return `Le zombie ${data.zombie_id} reçoit `
                + `${data.damage} dégât(s) et possède maintenant `
                + `${data.remaining_health} point(s) de vie.`;

        case "ZombieKilled":
            return `Le zombie ${data.zombie_id} est éliminé.`;

        case "SurvivorDamaged":
            return `Le survivant ${data.survivor_id} reçoit `
                + `${data.damage} dégât(s) et possède maintenant `
                + `${data.remaining_health} point(s) de vie.`;

        case "ZombieMoved":
            return `Le zombie ${data.zombie_id} se déplace de `
                + `${formatPosition(data.from)} vers `
                + `${formatPosition(data.to)}.`;

        case "ZombieOpenedDoor":
            return `Le zombie ${data.zombie_id} ouvre la porte en `
                + `${formatPosition(data.position)}.`;

        case "BarricadeDamaged":
            return `La barricade en ${formatPosition(data.position)} `
                + `perd ${data.damage} point(s) et possède maintenant `
                + `${data.remaining_resistance} point(s) de résistance.`;

        case "BarricadeDestroyed":
            return `La barricade en ${formatPosition(data.position)} `
                + "est détruite.";

        case "TurnEnded":
            return `Le tour ${data.turn} commence.`;

        default:
            return `Événement : ${event.type}`;
    }
}

async function handleCellClick(position) {
    const survivor = game.survivors[0];
    const door = getDoorAt(position);
    const zombie = getZombieAt(position);

    if (zombie) {
        selected = {
            type: "zombie",
            id: zombie.id,
        };

        render();
        writeLog(`Zombie sélectionné : ${zombie.id}`);
        return;
    }

    if (door) {
        selected = {
            type: "door",
            position,
        };

        render();
        writeLog(
            `Porte sélectionnée en ${positionKey(position)}`
        );
        return;
    }

    if (isAdjacent(survivor.position, position)) {
        try {
            await executeAction("/game/actions/move", {
                survivor_id: survivor.id,
                destination: position,
            });
        } catch (error) {
            writeLog(`Erreur de déplacement : ${error.message}`);
        }
    }
}

async function executeAction(path, payload = null) {
    const options = {
        method: "POST",
        headers: {
            "Content-Type": "application/json",
        },
    };

    if (payload !== null) {
        options.body = JSON.stringify(payload);
    }

    game = await api(path, options);
    selected = null;
    render();
}

function writeLog(message) {
    document.querySelector("#log").textContent = message;
}

document
    .querySelector("#enter-door-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/move", {
                survivor_id: game.survivors[0].id,
                destination: selected.position,
            });
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

document
    .querySelector("#open-door-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/open-door", {
                survivor_id: game.survivors[0].id,
                door_position: selected.position,
            });
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

document
    .querySelector("#close-door-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/close-door", {
                survivor_id: game.survivors[0].id,
                door_position: selected.position,
            });
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

document
    .querySelector("#barricade-door-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/barricade-door", {
                survivor_id: game.survivors[0].id,
                door_position: selected.position,
            });
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

document
    .querySelector("#attack-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/attack", {
                survivor_id: game.survivors[0].id,
                zombie_id: selected.id,
            });
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

document
    .querySelector("#shoot-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/shoot", {
                survivor_id: game.survivors[0].id,
                zombie_id: selected.id,
            });
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

document
    .querySelector("#end-turn-button")
    .addEventListener("click", async () => {
        try {
            await executeAction("/game/actions/end-turn");
        } catch (error) {
            writeLog(`Erreur : ${error.message}`);
        }
    });

refreshGame().catch((error) => {
    writeLog(
        `Impossible de charger la partie : ${error.message}`
    );
});