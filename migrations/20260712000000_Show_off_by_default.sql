-- The show_off command parameter is gone; cards default to public now.
ALTER TABLE guild_configs
    ALTER COLUMN guild_card_default_show_off SET DEFAULT TRUE;
UPDATE guild_configs
    SET guild_card_default_show_off = TRUE
    WHERE NOT guild_card_default_show_off;
