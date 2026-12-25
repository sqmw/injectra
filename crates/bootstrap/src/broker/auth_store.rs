use crate::{Challenge, Hello, Register, auth};
use injectra_core::{Error, ErrorKind, Result};
use std::collections::HashMap;
use std::time::{Duration, Instant};

struct PendingChallenge {
    hello: Hello,
    nonce: String,
    at: Instant,
}

#[derive(Default)]
pub(super) struct AuthStore {
    keys: HashMap<String, String>,
    challenges: HashMap<String, PendingChallenge>,
}

impl AuthStore {
    pub(super) fn register_artifact(&mut self, artifact: &str, key: &str) -> Result<()> {
        if !super::token(artifact) || auth::decode(key).is_none() {
            return Err(super::invalid("Invalid artifact identity or key"));
        }
        if let Some(old) = self.keys.get(artifact)
            && !auth::verify(old, key)
        {
            return Err(super::invalid(
                "Artifact key cannot change while registered",
            ));
        }
        self.keys.insert(artifact.to_string(), key.to_string());
        Ok(())
    }

    pub(super) fn unregister_artifact(&mut self, artifact: &str) {
        self.keys.remove(artifact);
    }

    pub(super) fn challenge(&mut self, hello: Hello) -> Result<Challenge> {
        if !super::token(&hello.artifact)
            || !super::token(&hello.instance)
            || hello.pid == 0
            || auth::decode(&hello.client_nonce).is_none()
        {
            return Err(super::invalid("Malformed bridge identity"));
        }
        if self.challenges.len() >= 128 {
            return Err(super::invalid("Too many pending bridge challenges"));
        }
        let key = self
            .keys
            .get(&hello.artifact)
            .ok_or_else(|| super::invalid("Unknown artifact"))?;
        let nonce = auth::random_token();
        let id = auth::random_token();
        let server_proof = auth::proof(
            key,
            "server",
            &hello.artifact,
            &hello.instance,
            hello.pid,
            &hello.client_nonce,
            &nonce,
        )
        .unwrap();
        self.challenges.insert(
            id.clone(),
            PendingChallenge {
                hello,
                nonce: nonce.clone(),
                at: Instant::now(),
            },
        );
        Ok(Challenge {
            challenge_id: id,
            server_nonce: nonce,
            server_proof,
        })
    }

    pub(super) fn authenticate(&mut self, register: Register) -> Result<Hello> {
        let c = self
            .challenges
            .remove(&register.challenge_id)
            .ok_or_else(|| super::invalid("Expired or consumed bridge challenge"))?;
        let key = self
            .keys
            .get(&c.hello.artifact)
            .ok_or_else(|| super::invalid("Unknown artifact"))?;
        let expected = auth::proof(
            key,
            "client",
            &c.hello.artifact,
            &c.hello.instance,
            c.hello.pid,
            &c.hello.client_nonce,
            &c.nonce,
        )
        .unwrap();
        if !auth::verify(&expected, &register.client_proof) {
            return Err(Error::prepare(
                ErrorKind::InvalidInput,
                "Invalid bridge proof",
            ));
        }
        Ok(c.hello)
    }

    pub(super) fn sweep(&mut self, lease: Duration) {
        self.challenges.retain(|_, c| c.at.elapsed() < lease);
    }
}
