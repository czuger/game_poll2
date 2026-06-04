import json
import logging
from datetime import datetime, timedelta
from typing import List, Tuple, Dict, Any

from pymongo import MongoClient

from poll.libs.misc.config import ConfigReader
from poll.libs.misc.logging.set_logging import set_logging

# Constante pour la période de rétention
MONTHS_TO_KEEP = 3


class JsonFormatter(logging.Formatter):
    """Formatter qui convertit les logs en format JSON."""

    def format(self, record: logging.LogRecord) -> str:
        """Formate le log record en JSON.

        Args:
            record : Enregistrement de log.

        Returns:
            String JSON formaté.
        """
        log_data = {
            "timestamp": datetime.fromtimestamp(record.created).isoformat(),
            "level": record.levelname,
            "message": record.getMessage()
        }

        # Ajoute les données extra si présentes
        if hasattr(record, 'extra_data'):
            log_data.update(record.extra_data)

        return json.dumps(log_data, ensure_ascii=False)


def setup_json_logger(log_file: str = "clean_log.json") -> logging.Logger:
    """Configure un logger qui écrit en format JSON.

    Args:
        log_file : Chemin du fichier de log.

    Returns:
        Logger configuré.
    """
    logger = logging.getLogger("clean_logger")
    logger.setLevel(logging.INFO)
    logger.handlers.clear()

    handler = logging.FileHandler(log_file, mode='w', encoding='utf-8')
    handler.setFormatter(JsonFormatter())
    logger.addHandler(handler)

    return logger


def clean(config_reader):
    """Nettoie les sondages en gardant uniquement les jeux votés dans les 6 derniers mois.

    Garde au minimum les 5 jeux les plus récemment votés.
    Log toutes les actions dans un fichier JSON unique.
    Utilise les variables globales db et votes.
    """
    connection_string = config_reader.get_mongo_connection_string()
    client = MongoClient(connection_string)
    db = client[config_reader.get_db_name()]
    votes = db.votes

    cutoff_date = datetime.now() - timedelta(days=30 * MONTHS_TO_KEEP)
    last_votes = get_last_vote_date_for_all_games(db)

    log_data: Dict[str, Any] = {
        "timestamp": datetime.now().isoformat(),
        "cutoff_date": cutoff_date.isoformat(),
        "operations": []
    }

    polls = db.poll_instances.find({})

    for poll in polls:
        games = poll['buttons']['games']

        # Identifie les jeux à supprimer avec leur dernière date de vote
        games_with_dates: List[Tuple[str, datetime]] = []
        for game_key in games.keys():
            game_gk = games[game_key]['key']
            last_vote = last_votes.get(game_gk)

            if last_vote is None or last_vote < cutoff_date:
                games_with_dates.append((game_key, last_vote))

        # Trie par date (les plus anciens d'abord, None en premier)
        games_with_dates.sort(key=lambda x: x[1] if x[1] else datetime.min)

        # Vérifie qu'on garde au moins 5 jeux
        games_remaining = len(games) - len(games_with_dates)
        if games_remaining < 5:
            keep_count = 5 - games_remaining
            # Les jeux gardés par la règle des 5 minimum
            for game_key, last_vote in games_with_dates[:keep_count]:
                log_data["operations"].append({
                    "action": "kept",
                    "reason": "minimum_5_games",
                    "poll_id": str(poll['_id']),
                    "poll_title": poll.get('title', str(poll['_id'])),
                    "game_key": game_key,
                    "game_name": games[game_key].get('name', game_key),
                    "last_vote": last_vote.isoformat() if last_vote else None
                })
            games_with_dates = games_with_dates[keep_count:]

        # Log des jeux supprimés
        for game_key, last_vote in games_with_dates:
            log_data["operations"].append({
                "action": "removed",
                "poll_id": str(poll['_id']),
                "poll_title": poll.get('title', str(poll['_id'])),
                "game_key": game_key,
                "game_name": games[game_key].get('name', game_key),
                "last_vote": last_vote.isoformat() if last_vote else None
            })

        # Log des jeux gardés (votes récents)
        removed_keys = {gk for gk, _ in games_with_dates}
        for game_key in games.keys():
            if game_key not in removed_keys:
                game_gk = games[game_key]['key']
                last_vote = last_votes.get(game_gk)
                log_data["operations"].append({
                    "action": "kept",
                    "reason": "recent_vote",
                    "poll_id": str(poll['_id']),
                    "poll_title": poll.get('title', str(poll['_id'])),
                    "game_key": game_key,
                    "game_name": games[game_key].get('name', game_key),
                    "last_vote": last_vote.isoformat() if last_vote else None
                })

        # Supprime les jeux
        if games_with_dates:
            unset_dict = {f"buttons.games.{game_key}": 1 for game_key, _ in games_with_dates}
            db.poll_instances.update_one(
                {"_id": poll['_id']},
                {"$unset": unset_dict}
            )

    # Écrit le log dans un fichier JSON unique
    log_directory = config_reader.get_log_directory()
    with open(f"/var/log/{log_directory}/clean_logs.log", "a", encoding="utf-8") as f:
        json.dump(log_data, f, indent=2, ensure_ascii=False)


def get_last_vote_date_for_all_games(db) -> Dict[str, datetime]:
    """Récupère la dernière date de vote pour tous les jeux.

    Utilise la variable globale votes.

    Returns:
        Dictionnaire avec clé de jeu comme clé et dernière date de vote comme valeur.
    """
    pipeline = [
        {
            "$unwind": "$votes"
        },
        {
            "$group": {
                "_id": "$votes.gk",
                "last_vote": {"$max": "$votes.t"}
            }
        }
    ]

    result = db.votes.aggregate(pipeline)
    return {
        doc["_id"]: datetime.fromisoformat(doc["last_vote"])
        for doc in result
    }


def main():
    # Import and initialize your ConfigReader

    config_reader = ConfigReader(config_file_path="config.json")  # Initialize with any required parameters

    set_logging(config_reader)

    # Initialize calculator
    clean(config_reader)


if __name__ == "__main__":
    # Exécute la fonction asynchrone
    main()
