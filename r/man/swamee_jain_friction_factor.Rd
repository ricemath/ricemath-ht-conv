\name{swamee_jain_friction_factor}
\alias{swamee_jain_friction_factor}
\alias{swamee_jain_friction_factor_f32}
\title{swamee_jain_friction_factor}
\description{
Tells you how much a rough pipe resists the fluid flowing through it. Use the Darcy friction factor to estimate pressure loss or to supply a heat transfer function.
}
\usage{
swamee_jain_friction_factor(re, rel_roughness)
swamee_jain_friction_factor_f32(re, rel_roughness)
}
\arguments{
\item{re}{Input of swamee_jain_friction_factor. See the README for its unit and limits.}
\item{rel_roughness}{Input of swamee_jain_friction_factor. See the README for its unit and limits.}
}
\value{
An object of class \code{htconv_estimate} with \code{value} and \code{out_of_range}.
\code{out_of_range} is NULL when every input is inside the validity range.
}
