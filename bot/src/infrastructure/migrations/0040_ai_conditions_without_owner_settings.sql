-- FlaggedByOmniModeration asks OpenAI with the bot operator's key, and both AI
-- conditions retry as the bot does, so neither stores a key or a retry setting
-- of its own. Every key an owner entered for OpenAI is deleted with its table,
-- as the condition's only scalar settings were that key and the retry; the
-- categories stay in their subtable.
DROP TABLE moderation_condition__flagged_by_omni_moderation;

ALTER TABLE moderation_condition__flagged_by_openrouter_instruction
    DROP COLUMN max_attempts;
ALTER TABLE moderation_condition__flagged_by_openrouter_instruction
    DROP COLUMN retry_delay_seconds;
